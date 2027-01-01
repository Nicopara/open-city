//! Codificación de vídeo de las capturas (`film.rs` y `showcase.rs`): VAAPI
//! (GPU) por defecto con vuelta a libx264 (CPU).
//!
//! `OC_ENCODER=auto|cpu|vaapi` (por defecto `auto`). En `auto` se usa VAAPI si
//! existe `/dev/dri/renderD128` y una prueba corta de ffmpeg pasa; si no, CPU.
//! Con `vaapi` forzado también se vuelve a CPU si la GPU no lo admite, para no
//! perder una grabación; `cpu` usa siempre libx264.

use bevy::prelude::*;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub const ENCODER_ENV: &str = "OC_ENCODER";
pub const VAAPI_DEVICE: &str = "/dev/dri/renderD128";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoder {
    Vaapi,
    Cpu,
}

impl Encoder {
    pub fn label(self) -> &'static str {
        match self {
            Encoder::Vaapi => "VAAPI (GPU, h264_vaapi)",
            Encoder::Cpu => "CPU (libx264)",
        }
    }
}

/// Elección pura del encoder según `OC_ENCODER` y si VAAPI está disponible.
/// `auto` (o un valor desconocido) prefiere GPU; `cpu` fuerza CPU; `vaapi`
/// usa GPU si se puede y, si no, vuelve a CPU.
pub fn pick_encoder(pref: Option<&str>, vaapi_ok: bool) -> Encoder {
    match pref.map(str::trim) {
        Some("cpu") => Encoder::Cpu,
        Some("vaapi") if !vaapi_ok => Encoder::Cpu,
        _ if vaapi_ok => Encoder::Vaapi,
        _ => Encoder::Cpu,
    }
}

/// Prueba corta (128×128, 3 fotogramas) de que VAAPI puede abrir el dispositivo
/// y codificar. Se hace una vez por proceso.
pub fn vaapi_disponible() -> bool {
    static LISTA: OnceLock<bool> = OnceLock::new();
    *LISTA.get_or_init(|| {
        if !Path::new(VAAPI_DEVICE).exists() {
            return false;
        }
        Command::new("ffmpeg")
            .args([
                "-v", "error", "-f", "lavfi", "-i", "color=c=black:s=128x128:r=30", "-frames:v", "3",
                "-vaapi_device", VAAPI_DEVICE, "-vf", "format=nv12,hwupload",
                "-c:v", "h264_vaapi", "-rc_mode", "CQP", "-qp", "18", "-f", "null", "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

/// Elige el encoder leyendo `OC_ENCODER` y lo anota en el registro.
pub fn elegir() -> Encoder {
    let pref = std::env::var(ENCODER_ENV).ok();
    let vaapi = vaapi_disponible();
    let enc = pick_encoder(pref.as_deref(), vaapi);
    if pref.as_deref().map(str::trim) == Some("vaapi") && enc == Encoder::Cpu {
        warn!("vídeo: OC_ENCODER=vaapi pedido pero VAAPI no está disponible; se usa CPU");
    }
    info!("vídeo: encoder {}", enc.label());
    enc
}

/// Argumentos completos de ffmpeg para pasar fotogramas crudos por la entrada
/// estándar y escribir un MP4 H.264 `yuv420p`. Si lo capturado no mide lo que
/// `goal`, lo reduce antes de codificar.
pub fn ffmpeg_args(out: &str, captured: (u32, u32), goal: (u32, u32), pixels: &str, fps: u32, encoder: Encoder) -> Vec<String> {
    let (cw, ch) = captured;
    let (tw, th) = goal;
    let mut args: Vec<String> = vec![
        "-y".into(), "-v".into(), "error".into(),
        "-f".into(), "rawvideo".into(), "-pix_fmt".into(), pixels.into(),
        "-s".into(), format!("{cw}x{ch}"), "-r".into(), fps.to_string(),
        "-i".into(), "-".into(), "-an".into(),
    ];
    let escala = (cw != tw || ch != th).then(|| format!("scale={tw}:{th}:flags=bicubic"));
    match encoder {
        Encoder::Vaapi => {
            let filtro = match escala {
                Some(escala) => format!("{escala},format=nv12,hwupload"),
                None => "format=nv12,hwupload".into(),
            };
            args.extend([
                "-vaapi_device".into(), VAAPI_DEVICE.into(),
                "-vf".into(), filtro,
                "-c:v".into(), "h264_vaapi".into(),
                "-rc_mode".into(), "CQP".into(), "-qp".into(), "18".into(),
                "-pix_fmt".into(), "yuv420p".into(), "-movflags".into(), "+faststart".into(),
                out.into(),
            ]);
        }
        Encoder::Cpu => {
            if let Some(escala) = escala {
                args.extend(["-vf".into(), escala]);
            }
            args.extend([
                "-c:v".into(), "libx264".into(),
                "-preset".into(), "veryfast".into(), "-crf".into(), "10".into(),
                "-pix_fmt".into(), "yuv420p".into(),
                out.into(),
            ]);
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_prefers_gpu_and_falls_back_to_cpu() {
        assert_eq!(pick_encoder(None, true), Encoder::Vaapi);
        assert_eq!(pick_encoder(None, false), Encoder::Cpu);
        assert_eq!(pick_encoder(Some("auto"), true), Encoder::Vaapi);
        assert_eq!(pick_encoder(Some("auto"), false), Encoder::Cpu);
        assert_eq!(pick_encoder(Some("cpu"), true), Encoder::Cpu);
        assert_eq!(pick_encoder(Some("cpu"), false), Encoder::Cpu);
        assert_eq!(pick_encoder(Some("vaapi"), true), Encoder::Vaapi);
        assert_eq!(pick_encoder(Some("vaapi"), false), Encoder::Cpu, "si no hay GPU no se pierde la grabación");
        assert_eq!(pick_encoder(Some("otro"), true), Encoder::Vaapi);
    }

    #[test]
    fn vaapi_args_upload_frames_and_downscale_when_needed() {
        let a = ffmpeg_args("out.mp4", (3840, 2160), (1920, 1080), "bgra", 60, Encoder::Vaapi);
        let s = a.join(" ");
        assert!(s.contains("-vaapi_device /dev/dri/renderD128"), "{s}");
        assert!(s.contains("scale=1920:1080:flags=bicubic,format=nv12,hwupload"), "{s}");
        assert!(s.contains("-c:v h264_vaapi -rc_mode CQP -qp 18"), "{s}");
        assert!(s.contains("-pix_fmt yuv420p") && s.contains("-movflags +faststart"), "{s}");
        let b = ffmpeg_args("out.mp4", (1920, 1080), (1920, 1080), "rgba", 60, Encoder::Vaapi);
        assert!(b.join(" ").contains("-vf format=nv12,hwupload"), "{b:?}");
        assert!(!b.join(" ").contains("scale="));
    }

    #[test]
    fn cpu_args_keep_x264_and_scale_if_needed() {
        let a = ffmpeg_args("out.mp4", (3840, 2160), (1920, 1080), "bgra", 60, Encoder::Cpu);
        let s = a.join(" ");
        assert!(s.contains("-c:v libx264 -preset veryfast -crf 10"), "{s}");
        assert!(s.contains("-vf scale=1920:1080:flags=bicubic"), "{s}");
        assert!(!s.contains("h264_vaapi"));
        let b = ffmpeg_args("out.mp4", (1920, 1080), (1920, 1080), "bgra", 60, Encoder::Cpu);
        assert!(!b.join(" ").contains("-vf"));
    }
}
