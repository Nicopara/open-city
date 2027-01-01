//! Mando: lectura del gamepad del sistema, zona muerta de los sticks, gatillos
//! analógicos y un mando sintético para pruebas y grabaciones (`OC_MANDO_DEMO=1`).
//!
//! El mando sintético es un componente `Gamepad` normal: los sistemas del juego
//! leen siempre `Query<&Gamepad>`, así que la demo recorre exactamente el mismo
//! camino y el mismo mapeo que un mando físico.

use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::prelude::*;

/// Zona muerta radial de los sticks (0..1).
pub const STICK_DEADZONE: f32 = 0.18;
/// Umbral del recorrido analógico de los gatillos (LT/RT).
pub const TRIGGER_THRESHOLD: f32 = 0.35;

/// Aplica zona muerta radial y reescala el recorrido restante a 0..1, sin salto
/// al salir de la zona muerta.
pub fn radial_deadzone(raw: Vec2, deadzone: f32) -> Vec2 {
    let len = raw.length();
    if !len.is_finite() || len <= deadzone || deadzone >= 1.0 {
        return Vec2::ZERO;
    }
    let scaled = ((len - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0);
    raw / len * scaled
}

/// Norte (Y) contextual ya resuelto este fotograma: `true` cuando se pulsó
/// sin estar al alcance de un vehículo y toca interactuar (puerta, tienda,
/// encargo, quiosco o minijuego). Lo escribe `boarding::enter_exit_vehicle`.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct MandoNorte {
    pub interactuar: bool,
}

/// Orden: resolver el contexto de Norte antes de los sistemas que consumen E.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct NorthContextSet;

/// Suma la dirección del teclado con el stick izquierdo en el plano de la
/// cámara y acota la longitud a 1: pulsar tecla y stick a la vez no acelera ni
/// duplica el movimiento.
pub fn move_vector(teclas: Vec3, fwd: Vec3, right: Vec3, stick: Vec2) -> Vec3 {
    let mut d = teclas + fwd * stick.y + right * stick.x;
    if d.length() > 1.0 {
        d = d.normalize();
    }
    d
}

/// Vista cómoda del primer mando conectado.
#[derive(Clone, Copy, Default)]
pub struct Mando<'a> {
    pad: Option<&'a Gamepad>,
}

impl<'a> Mando<'a> {
    pub fn new(pad: Option<&'a Gamepad>) -> Self {
        Self { pad }
    }

    pub fn first<'b>(pads: impl IntoIterator<Item = &'b Gamepad>) -> Mando<'b> {
        Mando::new(pads.into_iter().next())
    }

    pub fn pressed(&self, b: GamepadButton) -> bool {
        self.pad.is_some_and(|p| p.pressed(b))
    }

    pub fn just_pressed(&self, b: GamepadButton) -> bool {
        self.pad.is_some_and(|p| p.just_pressed(b))
    }

    pub fn just_released(&self, b: GamepadButton) -> bool {
        self.pad.is_some_and(|p| p.just_released(b))
    }

    /// Valor analógico de un botón o gatillo (los digitales dan 0 o 1).
    pub fn analog(&self, b: GamepadButton) -> f32 {
        self.pad.and_then(|p| p.get(b)).unwrap_or(0.0).clamp(0.0, 1.0)
    }

    /// Gatillo sostenido: digital pulsado o recorrido analógico por encima del umbral.
    pub fn trigger_held(&self, b: GamepadButton) -> bool {
        self.pressed(b) || self.analog(b) >= TRIGGER_THRESHOLD
    }

    /// Stick izquierdo con zona muerta radial (y positivo hacia delante/arriba).
    pub fn left_stick(&self) -> Vec2 {
        radial_deadzone(self.pad.map_or(Vec2::ZERO, |p| p.left_stick()), STICK_DEADZONE)
    }

    /// Stick derecho con zona muerta radial (y positivo hacia arriba).
    pub fn right_stick(&self) -> Vec2 {
        radial_deadzone(self.pad.map_or(Vec2::ZERO, |p| p.right_stick()), STICK_DEADZONE)
    }
}

/// Mando virtual para grabar y depurar sin hardware.
#[derive(Component, Debug, Default)]
pub struct MandoSintetico;

/// Estado de entrada que se aplica a un `Gamepad` sintético en un fotograma.
#[derive(Clone, Debug, Default)]
pub struct EntradaMando {
    /// Stick izquierdo en crudo (-1..1, y positivo arriba/delante).
    pub left: Vec2,
    /// Stick derecho en crudo (-1..1, y positivo arriba).
    pub right: Vec2,
    /// Recorrido de LT (0..1).
    pub lt: f32,
    /// Recorrido de RT (0..1).
    pub rt: f32,
    /// Botones digitales pulsados este fotograma.
    pub botones: Vec<GamepadButton>,
}

impl EntradaMando {
    pub fn boton(&mut self, b: GamepadButton) -> &mut Self {
        if !self.botones.contains(&b) {
            self.botones.push(b);
        }
        self
    }

    pub fn con(&mut self, b: GamepadButton, pressed: bool) -> &mut Self {
        if pressed {
            self.boton(b);
        } else {
            self.botones.retain(|x| *x != b);
        }
        self
    }
}

/// Escribe `entrada` en el `Gamepad` sintético conservando la semántica de
/// pulsación/relevación entre fotogramas (`just_pressed`/`just_released`).
pub fn aplicar_entrada(pad: &mut Gamepad, entrada: &EntradaMando) {
    let tiene = |b: GamepadButton| {
        entrada.botones.contains(&b)
            || match b {
                GamepadButton::LeftTrigger2 => entrada.lt >= TRIGGER_THRESHOLD,
                GamepadButton::RightTrigger2 => entrada.rt >= TRIGGER_THRESHOLD,
                _ => false,
            }
    };
    let digital = pad.digital_mut();
    digital.clear();
    for b in GamepadButton::all() {
        let want = tiene(b);
        if want && !digital.pressed(b) {
            digital.press(b);
        } else if !want && digital.pressed(b) {
            digital.release(b);
        }
    }
    let analog = pad.analog_mut();
    for b in GamepadButton::all() {
        analog.set(b, if entrada.botones.contains(&b) { 1.0 } else { 0.0 });
    }
    analog.set(GamepadAxis::LeftStickX, entrada.left.x.clamp(-1.0, 1.0));
    analog.set(GamepadAxis::LeftStickY, entrada.left.y.clamp(-1.0, 1.0));
    analog.set(GamepadAxis::RightStickX, entrada.right.x.clamp(-1.0, 1.0));
    analog.set(GamepadAxis::RightStickY, entrada.right.y.clamp(-1.0, 1.0));
    analog.set(GamepadButton::LeftTrigger2, entrada.lt.clamp(0.0, 1.0));
    analog.set(GamepadButton::RightTrigger2, entrada.rt.clamp(0.0, 1.0));
}

/// `OC_MANDO_DEMO=1`: mando sintético activo.
pub fn demo_activo() -> bool {
    std::env::var_os("OC_MANDO_DEMO").is_some()
}

fn showcase_activo() -> bool {
    std::env::var_os("OC_SHOWCASE").is_some()
}

/// Crea el mando sintético al arrancar si la demo está pedida.
pub fn spawn_demo(mut commands: Commands) {
    if demo_activo() {
        commands.spawn((
            Name::new("mando sintético"),
            Gamepad::default(),
            MandoSintetico,
        ));
    }
}

/// Guion propio de `OC_MANDO_DEMO=1` (~24 s en bucle) para probar el mapeo sin
/// hardware ni showcase. Con `OC_SHOWCASE` el guion lo lleva el showcase.
pub fn guion_demo(f: u32) -> EntradaMando {
    const TOTAL: u32 = 24 * 60;
    let f = f % TOTAL;
    let t = f as f32 / 60.0;
    let mut e = EntradaMando::default();
    let ventana = |a: f32, b: f32| (a..b).contains(&t);
    let pulsa = |frame: u32| f == frame;
    // Andar y mirar con los sticks.
    if ventana(0.5, 2.8) {
        e.left = Vec2::new(0.0, 1.0);
    }
    if ventana(1.0, 3.0) {
        e.right = Vec2::new(0.9, 0.0);
    }
    if ventana(2.8, 4.2) {
        e.right = Vec2::new(-0.6, -0.35);
    }
    if ventana(3.2, 4.0) {
        e.left = Vec2::new(-1.0, 0.0);
    }
    // Apuntar, cambiar de hombro varias veces y disparar.
    if ventana(4.5, 9.0) {
        e.lt = 1.0;
    }
    for s in [5.0, 5.9, 6.8, 7.7] {
        if pulsa((s * 60.0) as u32) {
            e.boton(GamepadButton::RightThumb);
        }
    }
    for s in [5.4, 6.4, 7.2, 8.1] {
        if ventana(s, s + 0.1) {
            e.rt = 1.0;
        }
    }
    // Agacharse y correr.
    if pulsa((9.5 * 60.0) as u32) || pulsa((11.5 * 60.0) as u32) {
        e.boton(GamepadButton::East);
    }
    if ventana(10.0, 12.0) {
        e.left = Vec2::new(0.0, 1.0);
        e.boton(GamepadButton::LeftTrigger);
    }
    // Recargar y cambiar de arma con la cruceta.
    if pulsa((12.5 * 60.0) as u32) {
        e.boton(GamepadButton::West);
    }
    if pulsa((13.0 * 60.0) as u32) {
        e.boton(GamepadButton::DPadRight);
    }
    if pulsa((13.5 * 60.0) as u32) {
        e.boton(GamepadButton::DPadLeft);
    }
    if pulsa((14.0 * 60.0) as u32) {
        e.boton(GamepadButton::DPadDown);
    }
    // Rueda con Select, stick, cruceta y A/B.
    if pulsa((15.0 * 60.0) as u32) || pulsa((18.6 * 60.0) as u32) || pulsa((21.0 * 60.0) as u32) {
        e.boton(GamepadButton::Select);
    }
    if ventana(15.4, 17.6) {
        let a = (t - 15.4) * 1.7;
        e.left = Vec2::new(a.cos(), a.sin()) * 0.9;
    }
    for s in [16.2, 16.7, 17.2] {
        if pulsa((s * 60.0) as u32) {
            e.boton(GamepadButton::DPadRight);
        }
    }
    for s in [16.4, 16.9, 17.4] {
        if pulsa((s * 60.0) as u32) {
            e.boton(GamepadButton::DPadUp);
        }
    }
    if pulsa((18.0 * 60.0) as u32) {
        e.boton(GamepadButton::South);
    }
    if pulsa((19.3 * 60.0) as u32) {
        e.boton(GamepadButton::East);
    }
    if pulsa((20.4 * 60.0) as u32) {
        e.boton(GamepadButton::Select);
    }
    e
}

/// Actualiza el mando sintético con el guion propio (solo sin `OC_SHOWCASE`).
pub fn paso_demo(
    mut pads: Query<&mut Gamepad, With<MandoSintetico>>,
    mut frame: Local<u32>,
) {
    if !demo_activo() || showcase_activo() {
        return;
    }
    let Ok(mut pad) = pads.single_mut() else { return };
    let entrada = guion_demo(*frame);
    *frame = frame.wrapping_add(1);
    aplicar_entrada(&mut pad, &entrada);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_deadzone_is_continuous_and_scales() {
        assert_eq!(radial_deadzone(Vec2::ZERO, STICK_DEADZONE), Vec2::ZERO);
        assert_eq!(radial_deadzone(Vec2::new(STICK_DEADZONE, 0.0), STICK_DEADZONE), Vec2::ZERO);
        // Justo fuera de la zona muerta arranca cerca de 0, sin escalón.
        let edge = radial_deadzone(Vec2::new(STICK_DEADZONE + 0.001, 0.0), STICK_DEADZONE);
        assert!(edge.x > 0.0 && edge.x < 0.01, "{edge:?}");
        let full = radial_deadzone(Vec2::new(1.0, 0.0), STICK_DEADZONE);
        assert!((full.x - 1.0).abs() < 1e-6);
        // La dirección se conserva y la diagonal se acota a 1.
        let diag = radial_deadzone(Vec2::new(1.0, 1.0), STICK_DEADZONE);
        assert!(diag.length() <= 1.0 + 1e-5 && (diag.x - diag.y).abs() < 1e-5);
        assert!(diag.x > 0.5);
        // Valores raros no rompen nada.
        assert_eq!(radial_deadzone(Vec2::new(f32::NAN, 0.0), STICK_DEADZONE), Vec2::ZERO);
        assert_eq!(radial_deadzone(Vec2::new(1.0, 0.0), 1.0), Vec2::ZERO);
    }

    #[test]
    fn keyboard_and_stick_combine_without_doubling() {
        let (fwd, right) = (Vec3::NEG_Z, Vec3::X);
        // Solo teclado y solo stick dan la misma dirección y longitud.
        assert!((move_vector(fwd, fwd, right, Vec2::ZERO) - fwd).abs().max_element() < 1e-5);
        assert!((move_vector(Vec3::ZERO, fwd, right, Vec2::new(0.0, 0.5)) - fwd * 0.5).abs().max_element() < 1e-5);
        // Teclado y stick a la vez: se acota a 1, no se duplica la velocidad.
        let both = move_vector(fwd, fwd, right, Vec2::new(0.0, 1.0));
        assert!((both.length() - 1.0).abs() < 1e-5);
        assert!((both.normalize() - fwd).length() < 1e-5);
        // Diagonal de stick: longitud <= 1 y dirección correcta.
        let diag = move_vector(Vec3::ZERO, fwd, right, Vec2::new(0.7, 0.7));
        assert!(diag.length() <= 1.0 + 1e-5 && diag.x > 0.0 && diag.z < 0.0);
        // Teclas opuestas al stick se compensan en vez de sumar.
        assert!(move_vector(fwd, fwd, right, Vec2::new(0.0, -1.0)).length() < 1e-5);
    }

    #[test]
    fn synthetic_pad_exposes_buttons_triggers_and_edges() {
        let mut pad = Gamepad::default();
        let mut e = EntradaMando { left: Vec2::new(0.5, -0.2), right: Vec2::new(-0.7, 0.4), lt: 0.8, rt: 0.0, botones: vec![GamepadButton::South] };
        aplicar_entrada(&mut pad, &e);
        let m = Mando::new(Some(&pad));
        assert!(m.pressed(GamepadButton::South) && m.just_pressed(GamepadButton::South));
        assert!(m.trigger_held(GamepadButton::LeftTrigger2));
        assert!(!m.trigger_held(GamepadButton::RightTrigger2));
        assert!(m.left_stick().length() > 0.0 && m.right_stick().length() > 0.0);
        // Si el botón sigue pulsado, el siguiente fotograma ya no es just_pressed.
        aplicar_entrada(&mut pad, &e);
        let m = Mando::new(Some(&pad));
        assert!(m.pressed(GamepadButton::South) && !m.just_pressed(GamepadButton::South));
        // Al soltarlo, just_released.
        e.botones.clear();
        e.lt = 0.0;
        aplicar_entrada(&mut pad, &e);
        let m = Mando::new(Some(&pad));
        assert!(!m.pressed(GamepadButton::South) && m.just_released(GamepadButton::South));
        assert!(!m.trigger_held(GamepadButton::LeftTrigger2));
    }

    #[test]
    fn demo_script_covers_the_controls_without_panicking() {
        let mut vistos = std::collections::HashSet::new();
        for f in 0..(24 * 60) {
            let e = guion_demo(f);
            for b in &e.botones {
                vistos.insert(*b);
            }
            if e.lt > 0.0 {
                vistos.insert(GamepadButton::LeftTrigger2);
            }
            if e.rt > 0.0 {
                vistos.insert(GamepadButton::RightTrigger2);
            }
        }
        for b in [
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::West,
            GamepadButton::LeftTrigger,
            GamepadButton::RightThumb,
            GamepadButton::Select,
            GamepadButton::DPadLeft,
            GamepadButton::DPadRight,
            GamepadButton::DPadUp,
            GamepadButton::DPadDown,
            GamepadButton::LeftTrigger2,
            GamepadButton::RightTrigger2,
        ] {
            assert!(vistos.contains(&b), "el guion no usa {b:?}");
        }
    }
}
