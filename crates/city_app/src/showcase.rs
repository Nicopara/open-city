//! Grabación de muestra para el vídeo: `OC_SHOWCASE=juego|coche` y
//! `OC_SHOWCASE_SALIDA=<vídeo>`. Misma idea que el tráiler (`film.rs`): ventana
//! oculta de 1920×1080, paso fijo de 1/60 s y cada fotograma a ffmpeg.
//!
//! Todas las acciones se guionizan con el **mando sintético** (`OC_MANDO_DEMO=1`,
//! `gameplay::mando::MandoSintetico`): se escribe un `Gamepad` normal fotograma a
//! fotograma, así que el juego recorre el mismo mapeo y camino que con un mando
//! físico (deadzone, gatillos, botones y flancos). Encima se dibuja un rótulo de
//! sección y la línea de botones activos del mando.
//!
//! - `juego` (41 s): rueda de armas (Select, stick, cruceta, A), mira del
//!   francotirador (LT, cruceta 50→22°, RT), ADS con cambio de hombro (R3),
//!   agacharse (B) y recorrido completo con mando.
//! - `coche` (5 s): roba el coche más cercano de la plaza, lo coloca en la
//!   avenida y lo conduce con el stick izquierdo y LB (nitro) para la cámara de
//!   acción y la viñeta de velocidad.

use crate::player::Driving;
use crate::traffic::Traffic;
use avian3d::prelude::*;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use city_physics::character::PlayerCharacter;
use city_stream::LoadedParcels;
use gameplay::mando::{aplicar_entrada, radial_deadzone, EntradaMando, MandoSintetico, STICK_DEADZONE, TRIGGER_THRESHOLD};
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::thread::JoinHandle;
use std::time::Duration;

const FPS: u32 = 60;
const QUEUE: usize = 12;
const WIDTH: f32 = 1920.0;
const HEIGHT: f32 = 1080.0;
const TAU: f32 = std::f32::consts::TAU;
/// Avenida recta y despejada para el bloque de coche (misma que el tráiler).
const COCHE_INICIO: Vec3 = Vec3::new(332.0, 0.0, 172.5);
const COCHE_RUMBO_DEG: f32 = 96.6;
const COCHE_KMH: f32 = 70.0;

pub fn enabled() -> bool {
    std::env::var_os("OC_SHOWCASE").is_some()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Guion {
    Juego,
    Coche,
}

impl Guion {
    fn parse() -> Self {
        match std::env::var("OC_SHOWCASE").as_deref() {
            Ok("coche") => Guion::Coche,
            _ => Guion::Juego,
        }
    }

    fn frames(self) -> u32 {
        match self {
            Guion::Juego => 41 * FPS,
            Guion::Coche => 5 * FPS,
        }
    }
}

#[derive(Component)]
struct Frame(u32);

#[derive(Component)]
struct CaptionText;

#[derive(Component)]
struct ActiveText;

#[derive(Resource)]
pub struct Showcase {
    guion: Guion,
    out: String,
    rolling: bool,
    frame: u32,
    asked: u32,
    got: u32,
    pipe: Option<SyncSender<(u32, Vec<u8>)>>,
    writer: Option<JoinHandle<()>>,
    entrada: EntradaMando,
    caption: &'static str,
    car_stolen: bool,
    car_steal_s: f32,
}

pub struct ShowcasePlugin;

impl Plugin for ShowcasePlugin {
    fn build(&self, app: &mut App) {
        if !enabled() {
            return;
        }
        let guion = Guion::parse();
        let out = std::env::var("OC_SHOWCASE_SALIDA").unwrap_or_else(|_| format!("showcase-{guion:?}.mp4"));
        info!("showcase: guion {guion:?}, salida {out}");
        app.insert_resource(Showcase {
            guion,
            out,
            rolling: false,
            frame: 0,
            asked: 0,
            got: 0,
            pipe: None,
            writer: None,
            entrada: EntradaMando::default(),
            caption: "Preparando la ciudad…",
            car_stolen: false,
            car_steal_s: 0.0,
        })
        .add_systems(Startup, spawn_hud)
        .add_systems(
            PreUpdate,
            (asegurar_mando, (coche_robar, guion_entrada).chain(), actualizar_hud)
                .chain()
                .after(bevy::input::InputSystems)
                .before(crate::menu::MenuInputSet),
        )
        .add_systems(PostUpdate, sacar_fotogramas)
        .add_observer(guardar_fotograma);
    }
}

// --- Rótulos en pantalla -----------------------------------------------------

fn spawn_hud(mut commands: Commands) {
    let font = |px: f32| TextFont { font_size: bevy::text::FontSize::Px(px), ..default() };
    // Rótulo de la sección, arriba y centrado.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(42.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(200),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(26.0), Val::Px(12.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.030, 0.024, 0.010, 0.86)),
            ))
            .with_child((
                Text::new(""),
                font(34.0),
                TextColor(Color::srgb(1.0, 0.953, 0.776)),
                CaptionText,
            ));
        });
    // Botones y ejes activos del mando, abajo a la izquierda.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(56.0),
                bottom: Val::Px(56.0),
                padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.030, 0.024, 0.010, 0.88)),
            GlobalZIndex(201),
        ))
        .with_child((
            Text::new("MANDO ▸ en reposo"),
            font(28.0),
            TextColor(Color::srgb(1.0, 0.824, 0.247)),
            ActiveText,
        ));
    // Nota fija: mando sintético por el mismo camino que uno físico.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(56.0),
                bottom: Val::Px(24.0),
                ..default()
            },
            GlobalZIndex(201),
        ))
        .with_child((
            Text::new("Mando sintético (OC_MANDO_DEMO=1) · mismo mapeo que un mando físico"),
            font(18.0),
            TextColor(Color::srgba(1.0, 0.88, 0.52, 0.78)),
        ));
}

fn actualizar_hud(
    st: Res<Showcase>,
    mut caption: Query<&mut Text, (With<CaptionText>, Without<ActiveText>)>,
    mut active: Query<&mut Text, (With<ActiveText>, Without<CaptionText>)>,
) {
    if let Ok(mut t) = caption.single_mut() {
        let want = st.caption;
        if t.0 != want {
            t.0 = want.to_string();
        }
    }
    if let Ok(mut t) = active.single_mut() {
        let want = describir_entrada(&st.entrada);
        if t.0 != want {
            t.0 = want;
        }
    }
}

/// Texto de la línea de entradas activas: ejes con zona muerta, gatillos y botones.
pub fn describir_entrada(e: &EntradaMando) -> String {
    let mut p: Vec<&str> = Vec::new();
    if radial_deadzone(e.left, STICK_DEADZONE).length() > 0.05 {
        p.push("Stick izq.");
    }
    if radial_deadzone(e.right, STICK_DEADZONE).length() > 0.05 {
        p.push("Stick der.");
    }
    if e.lt >= TRIGGER_THRESHOLD {
        p.push("LT apuntar");
    }
    if e.rt >= TRIGGER_THRESHOLD {
        p.push("RT disparar");
    }
    for (b, label) in [
        (GamepadButton::LeftTrigger, "LB correr/nitro"),
        (GamepadButton::South, "A confirmar/saltar"),
        (GamepadButton::East, "B agachar/cancelar"),
        (GamepadButton::West, "X recargar/radio"),
        (GamepadButton::North, "Y interactuar/vehículo"),
        (GamepadButton::RightThumb, "R3 cambiar hombro"),
        (GamepadButton::Select, "Select rueda"),
        (GamepadButton::Start, "Start pausa"),
        (GamepadButton::DPadUp, "Cruceta ↑ zoom"),
        (GamepadButton::DPadDown, "Cruceta ↓ zoom/manos"),
        (GamepadButton::DPadLeft, "Cruceta ← arma"),
        (GamepadButton::DPadRight, "Cruceta → arma"),
    ] {
        if e.botones.contains(&b) {
            p.push(label);
        }
    }
    if p.is_empty() {
        "MANDO ▸ en reposo".to_string()
    } else {
        format!("MANDO ▸ {}", p.join("  ·  "))
    }
}

// --- Guion con mando sintético ----------------------------------------------

/// Asegura el `Gamepad` sintético aunque no se haya pasado `OC_MANDO_DEMO=1`.
fn asegurar_mando(mut commands: Commands, pads: Query<(), With<MandoSintetico>>, mut hecho: Local<bool>) {
    if std::mem::replace(&mut *hecho, true) {
        return;
    }
    if pads.is_empty() {
        commands.spawn((Name::new("mando sintético"), Gamepad::default(), MandoSintetico));
    }
}

fn on(f: u32, start_s: f32, dur_s: f32) -> bool {
    let a = (start_s * FPS as f32).round() as u32;
    let b = (dur_s * FPS as f32).round().max(1.0) as u32;
    f >= a && f < a + b
}

fn pulsa(f: u32, s: f32) -> bool {
    f == (s * FPS as f32).round() as u32
}

fn pulsa_boton(f: u32, s: f32, e: &mut EntradaMando, b: GamepadButton) {
    if pulsa(f, s) {
        e.boton(b);
    }
}

fn sector_angle(i: usize) -> f32 {
    TAU * i as f32 / 8.0
}

/// Stick izquierdo durante la rueda: keyframes `(tiempo, ángulo)` interpolados
/// (se recorre el anillo con dwells para leer cada sector y se vuelve a Precisión).
fn stick_rueda(t: f32) -> Vec2 {
    let kf: &[(f32, f32)] = &[
        (0.55, 0.0),
        (1.00, 0.0),
        (1.20, sector_angle(2)),
        (1.95, sector_angle(2)),
        (2.15, sector_angle(3)),
        (2.75, sector_angle(3)),
        (2.95, sector_angle(4)),
        (3.35, sector_angle(4)),
        (3.55, sector_angle(5)),
        (3.95, sector_angle(5)),
        (4.15, sector_angle(6)),
        (4.55, sector_angle(6)),
        (4.75, sector_angle(1)),
        (5.35, sector_angle(1)),
        (5.55, sector_angle(2)),
        (8.70, sector_angle(2)),
    ];
    if t < kf[0].0 || t > kf[kf.len() - 1].0 {
        return Vec2::ZERO;
    }
    for w in kf.windows(2) {
        if t >= w[0].0 && t <= w[1].0 {
            let span = (w[1].0 - w[0].0).max(1e-4);
            let u = ((t - w[0].0) / span).clamp(0.0, 1.0);
            let a = w[0].1 + (w[1].1 - w[0].1) * u;
            return Vec2::new(a.sin(), a.cos()) * 0.95;
        }
    }
    Vec2::ZERO
}

/// Guion completo del bloque de juego (41 s): rueda, mira, ADS con hombro,
/// agacharse y recorrido de mando.
pub fn guion_juego(f: u32) -> EntradaMando {
    let t = f as f32 / FPS as f32;
    let mut e = EntradaMando::default();

    // 1) Rueda de armas (0–9 s): Select abre, stick recorre sectores, la
    // cruceta enfoca y previsualiza mirilla/cargador, A confirma (Precisión).
    pulsa_boton(f, 0.20, &mut e, GamepadButton::Select);
    e.left = stick_rueda(t);
    for s in [5.50, 5.85, 6.20, 6.55, 6.90] {
        pulsa_boton(f, s, &mut e, GamepadButton::DPadUp); // Mirilla: rojo, holo, 4×, 8× y vuelta a estándar
    }
    for s in [7.20, 7.45, 7.70] {
        pulsa_boton(f, s, &mut e, GamepadButton::DPadRight); // enfoca Cargador (tercera ranura)
    }
    pulsa_boton(f, 8.05, &mut e, GamepadButton::DPadUp); // Cargador ampliado
    pulsa_boton(f, 8.40, &mut e, GamepadButton::DPadDown); // y vuelve a estándar
    pulsa_boton(f, 8.78, &mut e, GamepadButton::South); // confirma francotirador

    // 2) Mira del francotirador (9–16.8 s): LT abre el visor, cruceta acerca
    // 50°→22°, RT dispara con retroceso.
    if on(f, 9.15, 7.25) {
        e.lt = 1.0;
    }
    for s in [10.10, 10.28, 10.46, 10.64, 10.82, 11.00, 11.18, 11.36, 11.54] {
        pulsa_boton(f, s, &mut e, GamepadButton::DPadUp);
    }
    for s in [12.30, 14.20] {
        if on(f, s, 0.08) {
            e.rt = 1.0;
        }
    }

    // 3) ADS normal y cambio de hombro (16.8–26.2 s): rifle con la cruceta,
    // cadera nítida de comparación, LT apunta con viñeta, R3 alterna hombros.
    pulsa_boton(f, 16.90, &mut e, GamepadButton::DPadLeft);
    pulsa_boton(f, 17.15, &mut e, GamepadButton::DPadLeft); // francotirador → pistola → rifle
    if on(f, 17.60, 1.30) {
        e.left = Vec2::new(0.0, 0.45);
    }
    if on(f, 19.40, 6.40) {
        e.lt = 1.0;
    }
    for s in [20.40, 21.70, 22.90, 24.10] {
        pulsa_boton(f, s, &mut e, GamepadButton::RightThumb);
    }
    if on(f, 20.90, 0.08) {
        e.rt = 1.0;
    }

    // 4) Agacharse (26.2–30 s): B alterna, FOV y viñeta suaves.
    pulsa_boton(f, 26.40, &mut e, GamepadButton::East);
    if on(f, 26.90, 1.80) {
        e.left = Vec2::new(0.0, 0.55);
    }
    pulsa_boton(f, 29.20, &mut e, GamepadButton::East);

    // 5) Recorrido completo con mando (30–41 s): sticks, LB, cruceta, LT/RT,
    // R3, X para recargar y Select/A/B en la rueda.
    if on(f, 30.05, 1.35) {
        e.left = Vec2::new(0.8, 0.9).normalize() * 0.6;
        e.right = Vec2::new(0.28 * ((t - 30.05) * TAU * 0.8).sin(), 0.10 * ((t - 30.05) * TAU * 0.6).sin());
    }
    if on(f, 30.35, 0.80) {
        e.boton(GamepadButton::LeftTrigger); // correr
    }
    pulsa_boton(f, 31.55, &mut e, GamepadButton::DPadRight);
    pulsa_boton(f, 31.80, &mut e, GamepadButton::DPadRight); // rifle → pistola → francotirador
    if on(f, 32.05, 2.35) {
        e.lt = 1.0;
    }
    for s in [32.50, 32.68, 32.86] {
        pulsa_boton(f, s, &mut e, GamepadButton::DPadUp);
    }
    if on(f, 33.30, 0.08) {
        e.rt = 1.0;
    }
    pulsa_boton(f, 33.90, &mut e, GamepadButton::West); // recargar mientras apunta
    pulsa_boton(f, 35.85, &mut e, GamepadButton::DPadRight);
    pulsa_boton(f, 36.10, &mut e, GamepadButton::DPadRight); // francotirador → lanzamisiles → rifle
    if on(f, 36.35, 2.35) {
        e.lt = 1.0;
    }
    pulsa_boton(f, 36.75, &mut e, GamepadButton::RightThumb);
    if on(f, 37.20, 0.08) {
        e.rt = 1.0;
    }
    pulsa_boton(f, 37.70, &mut e, GamepadButton::RightThumb);
    pulsa_boton(f, 39.05, &mut e, GamepadButton::Select); // abre rueda
    if on(f, 39.35, 0.50) {
        // recorre de Pistolas a Automáticas (sector 1) y confirma con A
        e.left = Vec2::new(sector_angle(1).sin(), sector_angle(1).cos()) * 0.95;
    }
    pulsa_boton(f, 39.95, &mut e, GamepadButton::South);
    pulsa_boton(f, 40.35, &mut e, GamepadButton::Select); // abre rueda
    pulsa_boton(f, 40.70, &mut e, GamepadButton::East); // y cancela con B
    e
}

fn caption_juego(f: u32) -> &'static str {
    let t = f as f32 / FPS as f32;
    if t < 9.0 {
        "RUEDA DE ARMAS · Select abre · Stick recorre sectores · Cruceta previsualiza accesorios · A confirma"
    } else if t < 16.8 {
        "MIRA DEL FRANCOTIRADOR · LT abre el visor · Cruceta 50°→22° · RT dispara · lente al 33 %, sin HUD"
    } else if t < 26.2 {
        "ADS AL HOMBRO · LT apunta con viñeta y desenfoque · R3 cambia de hombro (izq. ↔ der.)"
    } else if t < 30.0 {
        "AGACHARSE · B alterna agachado · el FOV se estrecha y la viñeta sube suave"
    } else {
        "TODO CON MANDO · sticks, LB, LT/RT, R3, cruceta, X para recargar y Select/A/B en la rueda"
    }
}

const CAPTION_COCHE: &str = "COCHE CON MANDO · Stick izquierdo acelera y gira · LB nitro · cámara de acción y viñeta de velocidad";

/// Entrada de conducción: stick izquierdo siguiendo la recta de la avenida y LB
/// para el nitro y la viñeta de velocidad.
fn entrada_coche(st: &Showcase, traffic: Option<&Traffic>, driving: &Driving, cars: &Query<&Transform, Without<PlayerCharacter>>) -> EntradaMando {
    let mut e = EntradaMando::default();
    if !st.car_stolen {
        return e;
    }
    let t = st.frame as f32 / FPS as f32;
    let Some(car_e) = driving.0 else { return e };
    let Ok(ct) = cars.get(car_e) else { return e };
    let rot = Quat::from_rotation_y(-COCHE_RUMBO_DEG.to_radians());
    let dir = rot * Vec3::NEG_Z;
    let along = (ct.translation - COCHE_INICIO).dot(dir) + 14.0;
    let target = COCHE_INICIO + dir * along;
    let to = (target - ct.translation).with_y(0.0).normalize_or_zero();
    let fwd = ct.rotation * Vec3::NEG_Z;
    let steer = (fwd.cross(to).y * 2.2).clamp(-1.0, 1.0);
    // player_input calcula `steer = -stick.x` y `throttle = stick.y`.
    e.left = Vec2::new(-steer, 1.0).normalize();
    if (0.1..3.8).contains(&t) {
        e.boton(GamepadButton::LeftTrigger);
    }
    let _ = traffic;
    e
}

/// Prepara el coche: lo roba cuando la ciudad ya está cargada.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn coche_robar(
    mut commands: Commands,
    real: Res<Time<Real>>,
    parcelas: Res<LoadedParcels>,
    mut traffic: Option<ResMut<Traffic>>,
    mut driving: ResMut<Driving>,
    mut player: Query<(Entity, &mut Transform, &mut Visibility), With<PlayerCharacter>>,
    ai_cars: Query<(Entity, &crate::traffic::AiCar, &Transform, &Collider, Option<&crate::driving::Character>), Without<PlayerCharacter>>,
    mut st: ResMut<Showcase>,
) {
    if st.guion != Guion::Coche || st.car_stolen {
        return;
    }
    if parcelas.0.len() < 10 || real.elapsed_secs() < 12.0 {
        return;
    }
    let Some(mut traffic) = traffic.as_deref_mut() else { return };
    let Ok((pe, mut pt, mut vis)) = player.single_mut() else { return };
    let nearest = ai_cars
        .iter()
        .filter(|(_, c, ..)| c.stealable)
        .min_by(|a, b| a.2.translation.distance(pt.translation).total_cmp(&b.2.translation.distance(pt.translation)));
    let Some((e, car, ct, col, who)) = nearest else { return };
    let (e, car_sim, car_id, ct) = (e, car.sim, car.id, *ct);
    let spec = who.map_or_else(|| crate::driving::spec_for(col), |c| c.0);
    let Some(_) = crate::driving::steal_car(
        &mut commands,
        &mut traffic,
        e,
        car_sim,
        car_id,
        &ct,
        spec,
        f32::INFINITY,
    ) else {
        return;
    };
    // Se coloca en la avenida recta a 70 km/h para el plano de conducción.
    let rot = Quat::from_rotation_y(-COCHE_RUMBO_DEG.to_radians());
    let at = crate::city::parked(COCHE_INICIO, rot * Vec3::NEG_Z, spec.rest_y_m, crate::city::AXLE_M);
    commands.entity(e).insert((at, LinearVelocity(rot * Vec3::NEG_Z * (COCHE_KMH / 3.6))));
    pt.translation = at.translation;
    *vis = Visibility::Hidden;
    commands.entity(pe).insert((RigidBodyDisabled, ColliderDisabled));
    driving.0 = Some(e);
    st.car_stolen = true;
    st.car_steal_s = real.elapsed_secs();
    info!("showcase: coche robado en ({:.0}, {:.0}) y colocado en ({:.0}, {:.0})", ct.translation.x, ct.translation.z, at.translation.x, at.translation.z);
}

/// Escribe la entrada sintética en el `Gamepad` y actualiza rótulo y estado.
#[allow(clippy::too_many_arguments)]
fn guion_entrada(
    real: Res<Time<Real>>,
    parcelas: Res<LoadedParcels>,
    mut pads: Query<&mut Gamepad, With<MandoSintetico>>,
    driving: Res<Driving>,
    traffic: Option<Res<Traffic>>,
    cars: Query<&Transform, Without<PlayerCharacter>>,
    mut st: ResMut<Showcase>,
) {
    if !st.rolling {
        let listo = parcelas.0.len() >= 10
            && real.elapsed_secs() >= 12.0
            && match st.guion {
                Guion::Juego => true,
                Guion::Coche => st.car_stolen && real.elapsed_secs() - st.car_steal_s >= 0.7,
            };
        if !listo {
            if let Ok(mut pad) = pads.single_mut() {
                aplicar_entrada(&mut pad, &EntradaMando::default());
            }
            return;
        }
        st.rolling = true;
        st.frame = 0;
        st.asked = 0;
        st.got = 0;
        info!("showcase: empieza el guion {:?}", st.guion);
    }
    let (entrada, caption) = match st.guion {
        Guion::Juego => (guion_juego(st.frame), caption_juego(st.frame)),
        Guion::Coche => (entrada_coche(&st, traffic.as_deref(), &driving, &cars), CAPTION_COCHE),
    };
    if let Ok(mut pad) = pads.single_mut() {
        aplicar_entrada(&mut pad, &entrada);
    }
    st.entrada = entrada;
    st.caption = caption;
}

/// Pide un fotograma por paso y cierra ffmpeg al acabar.
fn sacar_fotogramas(mut commands: Commands, mut strategy: ResMut<TimeUpdateStrategy>, mut fixed: ResMut<Time<Fixed>>, mut st: ResMut<Showcase>, mut exit: MessageWriter<AppExit>) {
    if !st.rolling {
        return;
    }
    let step = Duration::from_secs_f64(1.0 / FPS as f64);
    *strategy = TimeUpdateStrategy::ManualDuration(step);
    fixed.set_timestep(step);
    let total = st.guion.frames();
    if st.asked < total {
        if st.asked % FPS == 0 {
            info!("showcase: fotograma {}/{}", st.asked, total);
        }
        commands.spawn((Screenshot::primary_window(), Frame(st.asked)));
        st.asked += 1;
        st.frame += 1;
    } else if st.got == st.asked && st.writer.is_some() {
        st.pipe = None;
        if let Some(writer) = st.writer.take() {
            let _ = writer.join();
        }
        info!("showcase: {} fotogramas en {}", st.got, st.out);
        exit.write(AppExit::Success);
    }
}

fn writer(out: &str, size: UVec2, pixels: &str) -> std::io::Result<(SyncSender<(u32, Vec<u8>)>, JoinHandle<()>)> {
    let encoder = crate::encode::elegir();
    let goal = (WIDTH as u32, HEIGHT as u32);
    info!("showcase: grabando {}x{} → {}x{} con {}", size.x, size.y, goal.0, goal.1, encoder.label());
    let args = crate::encode::ffmpeg_args(out, (size.x, size.y), goal, pixels, FPS, encoder);
    let mut ffmpeg = Command::new("ffmpeg").args(&args).stdin(Stdio::piped()).spawn()?;
    let mut to = ffmpeg.stdin.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
    let (pipe, frames) = sync_channel::<(u32, Vec<u8>)>(QUEUE);
    let thread = std::thread::spawn(move || {
        let (mut early, mut next) = (BTreeMap::new(), 0);
        for (n, data) in frames {
            early.insert(n, data);
            while let Some(data) = early.remove(&next) {
                if let Err(e) = to.write_all(&data) {
                    error!("showcase: ffmpeg ya no recibe: {e}");
                    return;
                }
                next += 1;
            }
        }
        drop(to);
        match ffmpeg.wait() {
            Ok(s) if s.success() => {}
            other => error!("showcase: ffmpeg acabó mal: {other:?}"),
        }
    });
    Ok((pipe, thread))
}

fn guardar_fotograma(shot: On<ScreenshotCaptured>, frames: Query<&Frame>, mut st: ResMut<Showcase>) {
    let Ok(frame) = frames.get(shot.entity) else { return };
    let st = &mut *st;
    if st.writer.is_none() {
        use bevy::render::render_resource::TextureFormat as F;
        let size = shot.image.size();
        info!("showcase: capturando a {}x{}", size.x, size.y);
        let pixels = match shot.image.texture_descriptor.format {
            F::Bgra8Unorm | F::Bgra8UnormSrgb => "bgra",
            F::Rgba8Unorm | F::Rgba8UnormSrgb => "rgba",
            other => panic!("showcase: no sé grabar en {other:?}"),
        };
        let (pipe, thread) = writer(&st.out, shot.image.size(), pixels).unwrap_or_else(|e| panic!("showcase: no arranca ffmpeg: {e}"));
        (st.pipe, st.writer) = (Some(pipe), Some(thread));
    }
    if let (Some(pipe), Some(data)) = (&st.pipe, &shot.image.data) {
        let _ = pipe.send((frame.0, data.clone()));
    }
    st.got += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamepad_script_covers_every_required_control() {
        let mut botones = std::collections::HashSet::new();
        let (mut lt, mut rt, mut left) = (false, false, false);
        for f in 0..Guion::Juego.frames() {
            let e = guion_juego(f);
            assert!(!caption_juego(f).is_empty());
            for b in &e.botones {
                botones.insert(*b);
            }
            lt |= e.lt >= TRIGGER_THRESHOLD;
            rt |= e.rt >= TRIGGER_THRESHOLD;
            left |= radial_deadzone(e.left, STICK_DEADZONE).length() > 0.05;
        }
        assert!(lt && rt && left);
        for b in [
            GamepadButton::Select,
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::West,
            GamepadButton::RightThumb,
            GamepadButton::DPadUp,
            GamepadButton::DPadDown,
            GamepadButton::DPadLeft,
            GamepadButton::DPadRight,
            GamepadButton::LeftTrigger,
        ] {
            assert!(botones.contains(&b), "el guion no usa {b:?}");
        }
    }

    #[test]
    fn active_line_labels_held_axes_and_buttons() {
        let mut e = EntradaMando { left: Vec2::new(0.0, 1.0), lt: 0.9, ..default() };
        e.boton(GamepadButton::RightThumb);
        let s = describir_entrada(&e);
        assert!(s.contains("Stick izq.") && s.contains("LT apuntar") && s.contains("R3 cambiar hombro"), "{s}");
        assert_eq!(describir_entrada(&EntradaMando::default()), "MANDO ▸ en reposo");
        // Un stick dentro de la zona muerta no se anuncia.
        let muerto = EntradaMando { left: Vec2::new(0.1, 0.1), ..default() };
        assert!(!describir_entrada(&muerto).contains("Stick"));
    }
}
