// Desenfoque del personaje al apuntar: se lee una máscara de silueta (alfa) y se
// mezcla la pantalla con una versión desenfocada en espiral áurea, con un leve
// desaturado y oscurecido para que el cuerpo no tire la vista.
// Usa textureSampleLevel para no exigir flujo uniforme en ramas y bucles (WGSL).
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct CharacterBlurUniform {
    // params = (strength 0..1, radius_px at 1080p, aspect, viewport_height_px)
    params: vec4<f32>,
    // flags = (lite 0/1, high quality 0/1, _, _)
    flags: vec4<f32>,
};

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> blur: CharacterBlurUniform;
@group(0) @binding(3) var mask_tex: texture_2d<f32>;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0005), vec2<f32>(0.9995));
    let strength = clamp(blur.params.x, 0.0, 1.0);
    let aspect = max(blur.params.z, 0.1);
    let height = max(blur.params.w, 1.0);
    let base = textureSampleLevel(screen, samp, uv, 0.0);
    if (strength <= 0.004) {
        return vec4<f32>(base.rgb, 1.0);
    }
    // Salida rápida fuera de la silueta: solo se paga la máscara completa y los
    // taps del desenfoque donde el personaje está de verdad.
    if (textureSampleLevel(mask_tex, samp, uv, 0.0).a <= 0.002) {
        return vec4<f32>(base.rgb, 1.0);
    }

    // Máscara suavizada 3x3: la imagen va a media resolución, así que un texel
    // son dos píxeles de pantalla.
    let texel = vec2<f32>(2.0 / (aspect * height), 2.0 / height);
    var mask_sum = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let muv = clamp(uv + vec2<f32>(f32(x), f32(y)) * texel, vec2<f32>(0.0), vec2<f32>(1.0));
            mask_sum = mask_sum + textureSampleLevel(mask_tex, samp, muv, 0.0).a;
        }
    }
    let mask = smoothstep(0.02, 0.55, mask_sum / 9.0);
    if (mask <= 0.004) {
        return vec4<f32>(base.rgb, 1.0);
    }

    var taps: i32 = 8;
    if (blur.flags.x > 0.5) {
        taps = 4;
    } else if (blur.flags.y > 0.5) {
        taps = 12;
    }

    // Radio visible a ADS completo (~12 px a 1080p), siempre circular en píxeles.
    let radius_px = blur.params.y * strength * (height / 1080.0);
    let step_uv = vec2<f32>(radius_px / (aspect * height), radius_px / height);
    var sum = base.rgb;
    var weight = 1.0;
    for (var i = 0; i < 12; i = i + 1) {
        if (i >= taps) {
            break;
        }
        let fraction = (f32(i) + 0.5) / f32(taps);
        let r = sqrt(fraction);
        let angle = f32(i) * 2.39996323;
        let dir = vec2<f32>(cos(angle), sin(angle));
        let tap = clamp(uv + dir * r * step_uv, vec2<f32>(0.0005), vec2<f32>(0.9995));
        sum = sum + textureSampleLevel(screen, samp, tap, 0.0).rgb;
        weight = weight + 1.0;
    }
    var blurred = sum / weight;

    // El cuerpo desenfocado tampoco debe tirar la vista: algo menos de color y brillo.
    let luma = dot(blurred, vec3<f32>(0.2126, 0.7152, 0.0722));
    blurred = mix(blurred, vec3<f32>(luma), 0.30 * strength);
    blurred = blurred * (1.0 - 0.16 * strength);

    let col = mix(base.rgb, blurred, mask);
    return vec4<f32>(col, 1.0);
}
