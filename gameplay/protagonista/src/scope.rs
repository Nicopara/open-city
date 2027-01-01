//! Mira de francotirador en el juego: consume las reglas puras de `city_feel::scope`,
//! lee el apuntado/arma/cámara/ratón y cuelga [`RifleScope`] en la `MainCamera` mientras
//! la mira es visible.
//!
//! - [`update_scope`] (Update, después de `weapon::update_aiming` y antes de
//!   `player::third_person_camera`): decide si toca mirar (`Aiming` + Sniper + tercera
//!   persona a pie + sin menú/pausa + arma en la mano), aplica la rueda al zoom variable,
//!   dispara la patada del retroceso con `ShotFired` y avanza los muelles. Saca
//!   [`ScopeView`] para que la cámara y la mira CS lean el FOV y el estado `scoped`.
//! - [`sync_scope`] (PostUpdate): actualiza `RifleScope` in situ, lo inserta si falta o lo
//!   quita cuando la mira se cierra.
//!
//! Reset duro al cambiar de arma o salir de la vista local; sin mira y con el fundido a
//! cero no se toca nada.

use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use city_feel::{
    ScopeFrame, ScopeState, should_be_scoped, step_scope, step_zoom, trigger_shot_kick,
    use_lite_mode,
};
use city_render::rifle_scope::RifleScope;

use crate::game::{Paused, is_paused};
use crate::game::MenuOpen;
use crate::player::{CameraMode, Driving, MainCamera};
use crate::settings::Quality;
use crate::settings::Settings;
use crate::sound::{Clip, SoundBank};
use crate::weapon::{Aiming, Attachments, GripState, ShotFired, WeaponKind};

/// Volumen del foley de abrir/cerrar la mirilla y de cada tick de zoom.
pub const SCOPE_UP_VOLUME: f32 = 0.28;
pub const SCOPE_DOWN_VOLUME: f32 = 0.22;
pub const SCOPE_TICK_VOLUME: f32 = 0.16;
/// Frecuencia mínima (s) entre ticks del trinquete de zoom.
pub const SCOPE_TICK_RATE_LIMIT_S: f32 = 0.035;
/// Ticks de zoom como mucho en un solo fotograma.
pub const SCOPE_TICK_MAX_PER_FRAME: u32 = 2;

/// Clip y volumen del foley de abrir/cerrar la mirilla.
pub fn scope_transition_sound(entering: bool) -> (Clip, f32) {
    if entering {
        (Clip::ScopeUp, SCOPE_UP_VOLUME)
    } else {
        (Clip::ScopeDown, SCOPE_DOWN_VOLUME)
    }
}

/// Variación determinista de tono del trinquete de zoom (0,94..=1,06).
pub fn zoom_tick_speed(serial: u32) -> f32 {
    let slot = serial.wrapping_mul(0x9E37_79B9) >> 28;
    0.94 + slot as f32 * (0.12 / 15.0)
}

/// Ticks de trinquete que tocan para un cambio de `zoom_target`: uno por escalón
/// real, con tope por fotograma y límite de frecuencia. 0 si no cambió (tope).
pub fn zoom_tick_plan(
    prev_target: f32,
    next_target: f32,
    step: f32,
    now_s: f64,
    last_tick_s: f64,
) -> u32 {
    let delta = (next_target - prev_target).abs();
    if delta <= 1e-4 || now_s - last_tick_s < f64::from(SCOPE_TICK_RATE_LIMIT_S) {
        return 0;
    }
    let step = if step > 1e-4 { step } else { 0.12 };
    let ticks = (delta / step).round().max(1.0) as u32;
    ticks.min(SCOPE_TICK_MAX_PER_FRAME)
}

/// Estado de la mira que comparten la cámara, la mira CS y el shader.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct ScopeView {
    /// Apuntando por la mira ahora mismo (condición lógica de `should_be_scoped`).
    pub active: bool,
    /// Valores para `rifle_scope.wesl` y para ocultar el cuerpo.
    pub frame: ScopeFrame,
    /// FOV vertical objetivo (rad) para el zoom actual; la cámara lo usa si `active`.
    pub target_fov_rad: f32,
    /// Zoom suavizado [0, 1] (0 amplio, 1 estrecho).
    pub zoom_norm: f32,
    state: ScopeState,
    last_kind: Option<WeaponKind>,
    last_local: bool,
    kick_serial: u32,
    was_scoped: bool,
    zoom_tick_serial: u32,
    last_zoom_tick_s: f64,
}

impl Default for ScopeView {
    fn default() -> Self {
        Self {
            active: false,
            frame: ScopeFrame::default(),
            target_fov_rad: 0.0,
            zoom_norm: 0.0,
            state: ScopeState::initial(),
            last_kind: None,
            last_local: false,
            kick_serial: 0,
            was_scoped: false,
            zoom_tick_serial: 0,
            last_zoom_tick_s: f64::NEG_INFINITY,
        }
    }
}

/// Raíz de la HUD estática que se oculta mientras la mira está abierta.
/// Las marca `city_app::hud`; `city_app` reexporta este módulo.
#[derive(Component, Debug, Default)]
pub struct HudRoot;

pub struct ScopePlugin;

impl Plugin for ScopePlugin {
    fn build(&self, app: &mut App) {
        ensure_message::<ShotFired>(app);
        ensure_message::<MouseWheel>(app);
        app.init_resource::<ScopeView>()
            .add_systems(
                Update,
                update_scope
                    .after(crate::weapon::update_aiming)
                    .before(crate::player::third_person_camera),
            )
            .add_systems(PostUpdate, (sync_scope, hide_hud_when_scoped).chain());
    }
}

/// Oculta toda la HUD estática mientras la mira está abierta (o cerrándose) y
/// la vuelve a mostrar cuando se cierra del todo.
pub fn hide_hud_when_scoped(view: Res<ScopeView>, mut roots: Query<&mut Visibility, With<HudRoot>>) {
    let want = if view.active || view.frame.hide_body {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut vis in &mut roots {
        if *vis != want {
            *vis = want;
        }
    }
}

fn ensure_message<T: Message>(app: &mut App) {
    if !app.world().contains_resource::<Messages<T>>() {
        app.add_message::<T>();
    }
}

fn quality_tier(q: Option<Quality>) -> u32 {
    match q {
        Some(Quality::Low) => 0,
        Some(Quality::Medium) => 1,
        _ => 2,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_scope(
    time: Res<Time<Real>>,
    mut view: ResMut<ScopeView>,
    (pads, aiming): (Query<&Gamepad>, Option<Res<Aiming>>),
    grip: Option<Res<GripState>>,
    attachments: Option<Res<Attachments>>,
    driving: Option<Res<Driving>>,
    mode: Option<Res<CameraMode>>,
    menu: Option<Res<MenuOpen>>,
    paused: Option<Res<Paused>>,
    wheel_open: Option<Res<crate::weapon::WeaponWheelOpen>>,
    mut wheel: MessageReader<MouseWheel>,
    mut shots: MessageReader<ShotFired>,
    cam: Query<&MainCamera>,
    windows: Query<&Window, With<PrimaryWindow>>,
    bank: Option<Res<SoundBank>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs().min(city_feel::MAX_FRAME_DT);

    // La rueda se consume siempre para no dejar eventos viejos para la cámara.
    let mut wheel_y = 0.0_f32;
    for ev in wheel.read() {
        wheel_y += ev.y;
    }
    // Cruceta del mando: arriba acerca, abajo aleja (un escalón por pulsación).
    let mando = crate::mando::Mando::first(pads.iter());
    let dpad_y = i8::from(mando.just_pressed(GamepadButton::DPadUp)) as f32
        - i8::from(mando.just_pressed(GamepadButton::DPadDown)) as f32;
    let zoom_input = wheel_y + dpad_y;

    let mode = mode.map_or(CameraMode::ThirdPerson, |m| *m);
    let driving_now = driving.as_ref().is_some_and(|d| d.0.is_some());
    let kind = grip.as_ref().map_or(WeaponKind::Pistol, |g| g.kind);
    let local_view = mode == CameraMode::ThirdPerson && !driving_now;

    // Reset duro al cambiar de arma o salir de la vista local.
    let weapon_changed = view.last_kind != Some(kind);
    let left_local = view.last_local && !local_view;
    if weapon_changed || left_local {
        view.state.reset();
        view.active = false;
        view.frame = ScopeFrame::default();
        view.target_fov_rad = 0.0;
        view.zoom_norm = 0.0;
        view.kick_serial = 0;
        view.was_scoped = false;
    }
    view.last_kind = Some(kind);
    view.last_local = local_view;

    let mods = attachments.as_ref().map_or(crate::attachments::AttachmentMods::NEUTRAL, |a| a.mods(kind));
    let Some(spec) = kind.scope_spec_with(mods) else {
        for _ in shots.read() {}
        view.active = false;
        view.was_scoped = false;
        if view.frame.active {
            view.frame = ScopeFrame::default();
        }
        view.target_fov_rad = 0.0;
        return;
    };

    let aiming_now = aiming.as_ref().is_some_and(|a| a.0);
    let has_firearm = grip.as_ref().is_some_and(|g| !g.unarmed && !g.stowed);
    let modal = is_paused(&paused)
        || menu.as_ref().is_some_and(|m| m.0)
        || wheel_open.as_ref().is_some_and(|w| w.0);
    let scoped = should_be_scoped(local_view, false, false, modal, has_firearm, spec.uses_scope, aiming_now);

    // Foley de abrir/cerrar la mirilla: solo en transiciones reales y sin pausa/menú.
    if !modal {
        let entering = scoped && !view.was_scoped;
        let leaving = !scoped && view.was_scoped;
        if (entering || leaving)
            && let Some(bank) = bank.as_ref()
        {
            let (clip, volume) = scope_transition_sound(entering);
            bank.play(&mut commands, clip, volume, 1.0);
        }
    }
    view.was_scoped = scoped;

    // Zoom variable con la rueda o la cruceta solo con la mira abierta, con trinquete discreto.
    if scoped && spec.variable_zoom && zoom_input.abs() > 1e-4 {
        let before = view.state.zoom_target;
        let after = step_zoom(before, zoom_input, &spec);
        view.state.zoom_target = after;
        let now = time.elapsed_secs_f64();
        let ticks = zoom_tick_plan(before, after, spec.zoom_step, now, view.last_zoom_tick_s);
        if ticks > 0 {
            view.last_zoom_tick_s = now;
            for _ in 0..ticks {
                view.zoom_tick_serial = view.zoom_tick_serial.wrapping_add(1);
                if let Some(bank) = bank.as_ref() {
                    let speed = zoom_tick_speed(view.zoom_tick_serial);
                    bank.play(&mut commands, Clip::ScopeTick, SCOPE_TICK_VOLUME, speed);
                }
            }
        }
    }

    // Patada al disparar el francotirador; el X del *eyebox* es pseudoaleatorio determinista.
    for shot in shots.read() {
        if !scoped || shot.from.is_some() || shot.kind != WeaponKind::Sniper {
            continue;
        }
        view.kick_serial = view.kick_serial.wrapping_add(1);
        let hash = view.kick_serial.wrapping_mul(0x9E37_79B9);
        let random_x = ((hash >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
        trigger_shot_kick(&mut view.state, &spec, random_x);
    }

    // Sin mira y con el fundido ya a cero: nada que actualizar.
    if !scoped && !view.state.is_visible() {
        view.active = false;
        view.zoom_norm = view.state.zoom_norm;
        if view.frame.active {
            view.frame = ScopeFrame::default();
        }
        return;
    }

    let aspect = windows
        .single()
        .map_or(16.0 / 9.0, |w| (w.width() / w.height().max(1.0)).max(0.1));
    let (yaw, pitch) = cam.single().map_or((0.0, 0.0), |c| (c.yaw, c.pitch));
    let frame = step_scope(&mut view.state, scoped, &spec, yaw, pitch, aspect, dt);
    view.active = scoped;
    view.frame = frame;
    view.zoom_norm = frame.zoom_norm;
    view.target_fov_rad = frame.target_fov_deg.to_radians();
}

fn sync_scope(
    view: Res<ScopeView>,
    settings: Option<Res<Settings>>,
    mut commands: Commands,
    mut cam: Query<(Entity, Option<&mut RifleScope>), With<MainCamera>>,
) {
    let Ok((e, current)) = cam.single_mut() else { return };
    if !view.frame.active {
        if current.is_some() {
            commands.entity(e).remove::<RifleScope>();
        }
        return;
    }
    let lite = use_lite_mode(quality_tier(settings.as_ref().map(|s| s.quality)));
    let f = view.frame;
    let next = RifleScope {
        a: Vec4::new(0.5, 0.5, f.aspect, f.inner_radius),
        b: Vec4::new(f.outer_radius, f.vignette_opacity, f.eyebox.x, f.eyebox.y),
        c: Vec4::new(f.signed_defocus, f.iris, f.cross_scale, if lite { 1.0 } else { 0.0 }),
    };
    match current {
        Some(mut current) => {
            if current.a != next.a || current.b != next.b || current.c != next.c {
                current.a = next.a;
                current.b = next.b;
                current.c = next.c;
            }
        }
        None => {
            commands.entity(e).insert(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::{OneShotBaseSpeed, SoundPlugin};
    use bevy::input::touch::TouchPhase;
    use std::time::Duration;

    fn app_with_scope() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ScopePlugin));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
        app.insert_resource(Aiming(true));
        app.insert_resource(Driving::default());
        app.insert_resource(CameraMode::ThirdPerson);
        app.insert_resource(Settings::default());
        let mut grip = GripState::default();
        grip.kind = WeaponKind::Sniper;
        app.insert_resource(grip);
        app.world_mut().spawn(MainCamera { yaw: 0.0, pitch: 0.0 });
        app
    }

    fn cam_scope(app: &mut App) -> Option<RifleScope> {
        let mut q = app.world_mut().query_filtered::<Option<&RifleScope>, With<MainCamera>>();
        q.single(app.world()).ok().flatten().copied()
    }

    fn wheel(app: &mut App, y: f32) {
        app.world_mut().resource_mut::<Messages<MouseWheel>>().write(MouseWheel {
            unit: bevy::input::mouse::MouseScrollUnit::Line,
            x: 0.0,
            y,
            window: Entity::PLACEHOLDER,
            phase: TouchPhase::Moved,
        });
    }

    #[derive(Resource, Default)]
    struct ScopeWatch {
        added: u32,
        present: u32,
        changed_frames: u32,
        last: Option<RifleScope>,
    }

    fn watch_scope(
        mut w: ResMut<ScopeWatch>,
        added: Query<(), Added<RifleScope>>,
        current: Query<&RifleScope, With<MainCamera>>,
    ) {
        if !added.is_empty() {
            w.added += 1;
        }
        if let Ok(c) = current.single() {
            w.present += 1;
            if w.last.is_some_and(|l| l.a != c.a || l.b != c.b || l.c != c.c) {
                w.changed_frames += 1;
            }
            w.last = Some(*c);
        } else {
            w.last = None;
        }
    }

    #[test]
    fn zoom_keeps_rifle_scope_hanging_and_mutates_it_in_place() {
        let mut app = app_with_scope();
        app.init_resource::<ScopeWatch>();
        app.add_systems(Last, watch_scope);
        for _ in 0..30 {
            app.update();
        }
        assert!(cam_scope(&mut app).is_some(), "la lente está colgada al abrir");
        let last = cam_scope(&mut app);
        {
            let mut w = app.world_mut().resource_mut::<ScopeWatch>();
            w.added = 0;
            w.present = 0;
            w.changed_frames = 0;
            w.last = last;
        }
        for _ in 0..9 {
            wheel(&mut app, 1.0);
            app.update();
            assert!(cam_scope(&mut app).is_some(), "la lente sigue colgada en cada fotograma de zoom");
        }
        for _ in 0..120 {
            app.update();
            assert!(cam_scope(&mut app).is_some(), "la lente sigue colgada mientras asienta el zoom");
        }
        let w = app.world().resource::<ScopeWatch>();
        assert!(w.present >= 129, "presente todos los fotogramas de zoom: {}", w.present);
        assert_eq!(w.added, 0, "no se vuelve a insertar mientras dura el zoom");
        assert!(w.changed_frames >= 5, "los uniformes se actualizan in situ: {}", w.changed_frames);
        assert!(app.world().resource::<ScopeView>().zoom_norm > 0.9);
    }

    #[test]
    fn aiming_with_sniper_opens_the_scope_and_hangs_the_material() {
        let mut app = app_with_scope();
        for _ in 0..30 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(view.active && view.frame.active, "mira abierta");
        assert!(view.frame.vignette_opacity > 0.9 && view.frame.iris > 0.9);
        assert!(view.frame.hide_body);
        assert!((view.target_fov_rad.to_degrees() - 50.0).abs() < 1.5, "{}", view.target_fov_rad.to_degrees());
        let mat = cam_scope(&mut app).expect("RifleScope colgado de la cámara");
        assert!(mat.a.z > 1.0 && mat.b.y > 0.9 && mat.c.y > 0.9);
        assert_eq!(mat.c.w, 0.0, "calidad alta: sin modo lite");
        // Con calidad baja se activa el modo lite.
        app.world_mut().resource_mut::<Settings>().quality = Quality::Low;
        app.update();
        assert_eq!(cam_scope(&mut app).unwrap().c.w, 1.0);
    }

    #[test]
    fn releasing_aim_fades_out_and_removes_the_material() {
        let mut app = app_with_scope();
        for _ in 0..30 {
            app.update();
        }
        assert!(cam_scope(&mut app).is_some());
        app.world_mut().resource_mut::<Aiming>().0 = false;
        app.update();
        {
            let view = app.world().resource::<ScopeView>();
            assert!(!view.active, "ya no apunta");
            assert!(view.frame.active, "pero el iris sigue cerrándose");
        }
        for _ in 0..200 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(!view.frame.active && !view.frame.hide_body);
        assert!(cam_scope(&mut app).is_none(), "sin visor se quita el material");
    }

    #[test]
    fn changing_weapon_or_leaving_local_view_resets_hard() {
        let mut app = app_with_scope();
        for _ in 0..30 {
            app.update();
        }
        assert!(cam_scope(&mut app).is_some());
        // Cambiar a pistola: se limpia al instante.
        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Rifle;
        app.update();
        let view = *app.world().resource::<ScopeView>();
        assert!(!view.active && !view.frame.active && !view.frame.hide_body);
        assert!(cam_scope(&mut app).is_none());
        // Volver al francotirador y salir a cámara libre también limpia.
        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Sniper;
        for _ in 0..30 {
            app.update();
        }
        assert!(cam_scope(&mut app).is_some());
        *app.world_mut().resource_mut::<CameraMode>() = CameraMode::Fly;
        app.update();
        let view = *app.world().resource::<ScopeView>();
        assert!(!view.active && !view.frame.active);
        assert!(cam_scope(&mut app).is_none());
    }

    #[test]
    fn wheel_changes_zoom_and_shot_kicks_the_cross() {
        let mut app = app_with_scope();
        for _ in 0..30 {
            app.update();
        }
        let base_fov = app.world().resource::<ScopeView>().target_fov_rad.to_degrees();
        for _ in 0..9 {
            wheel(&mut app, 1.0);
            app.update();
        }
        for _ in 0..120 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(view.zoom_norm > 0.95, "zoom al máximo: {}", view.zoom_norm);
        let narrow_fov = view.target_fov_rad.to_degrees();
        assert!(narrow_fov < base_fov - 20.0, "{base_fov} -> {narrow_fov}");
        // Disparo: la cruz central salta y vuelve sola.
        app.world_mut().resource_mut::<Messages<ShotFired>>().write(ShotFired {
            kind: WeaponKind::Sniper,
            from: None,
        });
        app.update();
        let kicked = app.world().resource::<ScopeView>().frame.cross_scale;
        assert!(kicked > 1.0 || app.world().resource::<ScopeView>().frame.iris > 1.0);
        for _ in 0..200 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!((view.frame.cross_scale - 1.0).abs() < 0.01);
        assert!((view.frame.iris - 1.0).abs() < 0.01);
    }

    #[test]
    fn paused_or_menu_prevents_scoping() {
        let mut app = app_with_scope();
        app.insert_resource(Paused { active: true });
        for _ in 0..30 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(!view.active && !view.frame.active);
        assert!(cam_scope(&mut app).is_none());
    }

    #[test]
    fn hud_roots_hide_while_scoped_and_return_when_closed() {
        let mut app = app_with_scope();
        let hud = app.world_mut().spawn((HudRoot, Visibility::Inherited)).id();
        for _ in 0..30 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(view.active && view.frame.hide_body);
        assert_eq!(*app.world().get::<Visibility>(hud).unwrap(), Visibility::Hidden, "HUD oculta con la mira abierta");
        app.world_mut().resource_mut::<Aiming>().0 = false;
        for _ in 0..200 {
            app.update();
        }
        let view = *app.world().resource::<ScopeView>();
        assert!(!view.active && !view.frame.hide_body);
        assert_eq!(*app.world().get::<Visibility>(hud).unwrap(), Visibility::Inherited, "HUD restaurada al cerrar");
    }

    fn scope_audio_app(enabled: bool) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::audio::AudioPlugin::default(),
            ScopePlugin,
            SoundPlugin { enabled },
        ));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
        app.insert_resource(Aiming(true));
        app.insert_resource(Driving::default());
        app.insert_resource(CameraMode::ThirdPerson);
        app.insert_resource(Settings::default());
        let mut grip = GripState::default();
        grip.kind = WeaponKind::Sniper;
        app.insert_resource(grip);
        app.world_mut().spawn(MainCamera { yaw: 0.0, pitch: 0.0 });
        app
    }

    fn take_scope_sounds(app: &mut App) -> usize {
        let old: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<OneShotBaseSpeed>>()
            .iter(app.world())
            .collect();
        for e in &old {
            app.world_mut().despawn(*e);
        }
        old.len()
    }

    #[test]
    fn zoom_tick_helpers_are_bounded_and_varied() {
        let up = scope_transition_sound(true);
        let down = scope_transition_sound(false);
        assert_eq!(up.0, Clip::ScopeUp);
        assert_eq!(down.0, Clip::ScopeDown);
        assert!(down.1 < up.1, "cerrar suena más suave que abrir");
        assert!((0.14..=0.20).contains(&SCOPE_TICK_VOLUME));
        let mut speeds = std::collections::HashSet::new();
        for serial in 0..16 {
            let s = zoom_tick_speed(serial);
            assert!((0.94..=1.06).contains(&s), "tono {s}");
            speeds.insert(s.to_bits());
        }
        assert!(speeds.len() > 4, "el trinquete no es monótono");
        // Sin cambio de zoom (tope) no toca tick.
        assert_eq!(zoom_tick_plan(1.0, 1.0, 0.12, 10.0, -1.0), 0);
        // Un escalón real: un tick.
        assert_eq!(zoom_tick_plan(0.0, 0.12, 0.12, 10.0, -1.0), 1);
        // Límite de frecuencia.
        assert_eq!(zoom_tick_plan(0.0, 0.12, 0.12, 1.02, 1.0), 0);
        // Tope de ticks por fotograma si llegan varios escalones.
        assert_eq!(zoom_tick_plan(0.0, 0.36, 0.12, 10.0, -1.0), SCOPE_TICK_MAX_PER_FRAME);
        assert_eq!(zoom_tick_plan(0.0, 1.0, 0.12, 10.0, -1.0), SCOPE_TICK_MAX_PER_FRAME);
    }

    #[test]
    fn scope_transition_sounds_follow_open_close_and_respect_mute() {
        let mut app = scope_audio_app(true);
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, false);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "abrir la mira suena una vez");
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "mantener la mira no repite");

        // Silenciado: cerrar y volver a abrir no suenan; desmutear no recupera nada.
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, true);
        app.world_mut().resource_mut::<Aiming>().0 = false;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "silenciado no suena al cerrar");
        app.world_mut().resource_mut::<Aiming>().0 = true;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "silenciado no suena al abrir");
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, false);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "desmutear no dispara un sonido atrasado");

        app.world_mut().resource_mut::<Aiming>().0 = false;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "cerrar la mira suena una vez");
        for _ in 0..10 {
            app.update();
            assert_eq!(take_scope_sounds(&mut app), 0, "el iris cerrándose no repite");
        }
    }

    #[test]
    fn scope_change_or_leaving_local_does_not_close_sound() {
        let mut app = scope_audio_app(true);
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, false);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "mira abierta al empezar");

        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Rifle;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "cambiar de arma no suena");

        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Sniper;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "reabrir con el francotirador");
        *app.world_mut().resource_mut::<CameraMode>() = CameraMode::Fly;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "salir de la vista local no suena");

        *app.world_mut().resource_mut::<CameraMode>() = CameraMode::ThirdPerson;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "volver a la vista local reabre");
        app.insert_resource(Paused { active: true });
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "pausar no suena");
        app.world_mut().resource_mut::<Paused>().active = false;
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "al salir de pausa se reabre con sonido");
    }

    #[test]
    fn zoom_ticks_follow_wheel_changes_with_rate_limit_and_top_cap() {
        let mut app = scope_audio_app(true);
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, false);
        app.update();
        let _ = take_scope_sounds(&mut app);

        wheel(&mut app, 1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "primer escalón suena");
        let serial = app.world().resource::<ScopeView>().zoom_tick_serial;

        wheel(&mut app, 1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "limitado por frecuencia");
        assert_eq!(app.world().resource::<ScopeView>().zoom_tick_serial, serial);

        for _ in 0..3 {
            app.update();
        }
        wheel(&mut app, 1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 1, "pasado el límite suena");

        // En el tope de zoom la rueda no cambia nada y no suena.
        app.world_mut().resource_mut::<ScopeView>().state.zoom_target = 1.0;
        for _ in 0..4 {
            app.update();
        }
        wheel(&mut app, 1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "en el tope no suena");

        // Con la mira cerrada (cadera) la rueda tampoco suena.
        app.world_mut().resource_mut::<Aiming>().0 = false;
        for _ in 0..3 {
            app.update();
        }
        let _ = take_scope_sounds(&mut app);
        wheel(&mut app, -1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "en cadera no suena");
    }

    #[test]
    fn scope_sounds_respect_disabled_bank() {
        let mut app = scope_audio_app(false);
        app.world_mut().resource_mut::<SoundBank>().set_volume(0.8, false);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "OC_SOUND=0 no suena al abrir");
        wheel(&mut app, 1.0);
        app.update();
        assert_eq!(take_scope_sounds(&mut app), 0, "OC_SOUND=0 no suena al hacer zoom");
    }
}
