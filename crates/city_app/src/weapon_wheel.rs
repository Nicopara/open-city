//! Rueda de armas radial con arquetipos dinámicos, accesorios en cruz y
//! animación por muelles (`FloatSpring` + `BakedCurve`). Todo nativo: un
//! `UiMaterial` WGSL y nodos de Bevy, sin tocar `Time<Virtual>` ni
//! `PhysicsTime` (multijugador-safe). Compila con la feature opcional `wheel`.
//!
//! ```bash
//! cargo run -p city_app --features wheel
//! ```
//! `OC_WEAPON_WHEEL=1` la abre al arrancar, `OC_WEAPON_WHEEL_DEMO=1` la anima
//! sola y `OC_ARMAS=1` da todas las armas (ya en `weapon.rs`).

use crate::attachments::{AttachmentId, AttachmentMods, AttachmentSlot, attachments_for, weapon_stats};
use crate::player::Notice;
use crate::sound::{Clip, SoundBank};
use crate::weapon::{Ammo, Attachments, GripState, MAX_RESERVE, SelectWeapon, WeaponKind};
use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::input::mouse::MouseWheel;
use bevy::math::Vec2;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::window::{CursorGrabMode, CursorOptions, CursorMoved, PrimaryWindow};
use city_feel::{BakedCurve, FeelCurveKind, FloatSpring};

/// Arquetipos visibles como máximo. La geometría se adapta a `ARCHETYPES.len()`.
pub const MAX_SLOTS: usize = 16;
/// Radio de las etiquetas dentro de la corona (coordenadas normalizadas; 1 = media
/// dimensión menor). Coincide con el centro de la banda 0.66..0.88 del shader.
const LABEL_RADIUS: f32 = 0.77;
/// Radio de la cruz de accesorios dentro del vacío central (normalizado).
const CROSS_RADIUS: f32 = 0.255;
/// Cuánto se separa un slot de accesorios al pasar por encima (normalizado).
const CROSS_EXPAND: f32 = 0.022;
/// Tamaño de cada ranura flotante de accesorio en `vmin` (solo línea + puntos).
const CROSS_CARD_W_VMIN: f32 = 12.0;
const CROSS_CARD_H_VMIN: f32 = 4.6;
/// Alto de la marca abstracta de sector en `vmin`.
const LABEL_H_VMIN: f32 = 6.2;
/// Fuerza del hundimiento 2.5D (0 = sin hundimiento).
pub const SAG_STRENGTH: f32 = 0.12;
/// Tiempo que hay que mantener Tab para que soltar equipe (flick).
pub const FLICK_HOLD_S: f32 = 0.22;
const TAU: f32 = std::f32::consts::TAU;

// --- Arquetipos (data-driven, extensible) -----------------------------------

/// Qué guarda un arquetipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotContent {
    /// Una o varias armas (con rueda o Q/E se ciclea entre ellas).
    Weapons(&'static [WeaponKind]),
    /// Manos vacías (`SelectWeapon(None)`).
    EmptyHands,
    /// Hueco reservado (tenue, discontinuo, "VACÍO · PRÓXIMAMENTE").
    Vacant,
}

/// Ficha de un arquetipo de la rueda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Archetype {
    pub name: &'static str,
    pub short: &'static str,
    pub content: SlotContent,
}

/// Catálogo inicial de 8 arquetipos. Añadir uno reparte la rueda sola.
pub const ARCHETYPES: &[Archetype] = &[
    Archetype { name: "Corta / Pistolas", short: "Pistolas", content: SlotContent::Weapons(&[WeaponKind::Pistol]) },
    Archetype { name: "Asalto / Automáticas", short: "Automáticas", content: SlotContent::Weapons(&[WeaponKind::Rifle]) },
    Archetype { name: "Precisión", short: "Precisión", content: SlotContent::Weapons(&[WeaponKind::Sniper]) },
    Archetype { name: "Pesadas / Explosivas", short: "Explosivas", content: SlotContent::Weapons(&[WeaponKind::Launcher]) },
    Archetype { name: "Escopetas", short: "Escopetas", content: SlotContent::Vacant },
    Archetype { name: "Cuerpo a cuerpo / Utilidad", short: "Cuerpo a cuerpo", content: SlotContent::Vacant },
    Archetype { name: "Especial / Experimental", short: "Especial", content: SlotContent::Vacant },
    Archetype { name: "Manos vacías", short: "Manos vacías", content: SlotContent::EmptyHands },
];

/// Ángulo central del sector `index` (0 arriba, sentido horario).
pub fn sector_angle(index: usize, count: usize) -> f32 {
    let count = count.max(1);
    index as f32 * TAU / count as f32
}

/// Sector bajo un ángulo (0 arriba, horario), para cualquier tamaño de rueda.
pub fn sector_from_theta(theta: f32, count: usize) -> usize {
    let count = count.max(1);
    let dv = TAU / count as f32;
    let normalized = (theta.rem_euclid(TAU) / dv).round() as i64;
    normalized.rem_euclid(count as i64) as usize
}

/// Dirección (x derecha, y abajo) del centro de un sector.
pub fn sector_dir(index: usize, count: usize) -> Vec2 {
    let a = sector_angle(index, count);
    Vec2::new(a.sin(), -a.cos())
}

/// Proyección 2.5D compartida con `weapon_wheel.wesl` (`project_25d`). El lado
/// hacia el que apunta `tilt` se hunde; el opuesto se levanta. Con
/// `strength = 0` es la identidad (`reduced_motion`).
pub fn project_25d(p: Vec2, tilt: Vec2, strength: f32) -> Vec2 {
    let denom = (1.0 + strength * p.dot(tilt)).max(0.25);
    p / denom
}

/// Fuerza de hundimiento según `reduced_motion`.
pub fn sag_strength(reduced_motion: bool) -> f32 {
    if reduced_motion { 0.0 } else { SAG_STRENGTH }
}

/// Posición normalizada (en `[-1, 1]`, donde `1 = 50vmin`) de una de las 5
/// ranuras de accesorios en fila horizontal en la parte baja del círculo central.
pub fn dock_slot_norm(index: usize, expand: f32) -> Vec2 {
    const DOCK_Y: f32 = 0.30;
    const DOCK_STEP: f32 = 0.172;
    let x = (index as f32 - 2.0) * DOCK_STEP;
    Vec2::new(x, DOCK_Y - 0.025 * expand)
}

/// Radio interior del círculo central (coincide con `hub_ring` de `weapon_wheel.wesl`).
const HUB_RADIUS: f32 = 0.642;
const DOCK_W_VMIN: f32 = 7.6;
const DOCK_H_VMIN: f32 = 6.4;
/// Silueta negra del toro de Osborne para el emblema superior del hub.
pub const BULL_ASSET_PATH: &str = "ui/toro_osborne.png";
/// Posición y tamaño del emblema dentro del hub, en `vmin` (12 en punto).
const BULL_TOP_VMIN: f32 = 2.2;
const BULL_BADGE_W_VMIN: f32 = 11.4;
const BULL_BADGE_H_VMIN: f32 = 10.4;
const BULL_W_VMIN: f32 = 9.4;
const BULL_H_VMIN: f32 = 9.2;

/// Centro y media dimensión menor de la ventana para la geometría radial.
fn hub_geometry(window: Option<&Window>) -> (Vec2, f32) {
    let (win_w, win_h) = window.map_or((1920.0, 1080.0), |w| (w.width(), w.height()));
    (Vec2::new(win_w * 0.5, win_h * 0.5), win_w.min(win_h) * 0.5)
}

/// `true` si `pos` cae dentro del círculo central (hub) de la rueda.
fn in_hub(pos: Vec2, center: Vec2, half: f32) -> bool {
    (pos - center).length() < half * HUB_RADIUS
}

/// Posición (px respecto al centro) de una ranura de accesorios.
/// Usa la misma `project_25d` que el shader y las etiquetas.
pub fn cross_slot_position(index: usize, half: f32, open_val: f32, tilt: Vec2, sag: f32, expand: f32) -> Vec2 {
    project_25d(dock_slot_norm(index, expand), tilt, sag) * open_val * half
}

/// Dibuja un logo vectorial geométrico minimalista (solo líneas y formas Bevy UI)
/// para cada una de las 5 ranuras: Mirilla, Boca, Barril, Cargador y Culata.
fn spawn_slot_logo(commands: &mut Commands, slot: AttachmentSlot, parent: Entity) {
    let canvas = commands
        .spawn((
            Node {
                position_type: PositionType::Relative,
                width: Val::VMin(4.4),
                height: Val::VMin(2.8),
                ..default()
            },
            ChildOf(parent),
        ))
        .id();
    let line = Color::srgba(1.0, 0.94, 0.72, 0.95);
    let dim = Color::srgba(1.0, 0.824, 0.247, 0.55);
    let bar = |commands: &mut Commands, l: f32, t: f32, w: f32, h: f32, c: Color| {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::VMin(l),
                top: Val::VMin(t),
                width: Val::VMin(w),
                height: Val::VMin(h),
                border_radius: BorderRadius::all(Val::VMin(h * 0.5)),
                ..default()
            },
            BackgroundColor(c),
            ChildOf(canvas),
        ));
    };
    match slot {
        // Mirilla: aro + cruceta fina + punto central.
        AttachmentSlot::Optic => {
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::VMin(1.2),
                    top: Val::VMin(0.4),
                    width: Val::VMin(2.0),
                    height: Val::VMin(2.0),
                    border: UiRect::all(Val::VMin(0.18)),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    ..default()
                },
                BorderColor::all(line),
                ChildOf(canvas),
            ));
            bar(commands, 0.65, 1.31, 0.85, 0.18, dim);
            bar(commands, 2.90, 1.31, 0.85, 0.18, dim);
            bar(commands, 2.11, 0.02, 0.18, 0.70, dim);
            bar(commands, 2.11, 2.08, 0.18, 0.70, dim);
            bar(commands, 2.03, 1.23, 0.34, 0.34, YELLOW);
        }
        // Boca / Cañón: cilindro horizontal con 3 ranuras verticales de escape.
        AttachmentSlot::Muzzle => {
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::VMin(0.5),
                    top: Val::VMin(0.75),
                    width: Val::VMin(3.4),
                    height: Val::VMin(1.3),
                    border: UiRect::all(Val::VMin(0.18)),
                    border_radius: BorderRadius::all(Val::VMin(0.25)),
                    ..default()
                },
                BorderColor::all(line),
                ChildOf(canvas),
            ));
            bar(commands, 1.45, 0.98, 0.22, 0.84, YELLOW);
            bar(commands, 2.10, 0.98, 0.22, 0.84, YELLOW);
            bar(commands, 2.75, 0.98, 0.22, 0.84, YELLOW);
        }
        // Barril: doble rail horizontal largo + anillo en la boca.
        AttachmentSlot::Barrel => {
            bar(commands, 0.25, 0.82, 3.65, 0.22, line);
            bar(commands, 0.25, 1.76, 3.65, 0.22, dim);
            bar(commands, 3.68, 0.62, 0.24, 1.56, YELLOW);
            bar(commands, 0.25, 0.62, 0.24, 1.56, line);
        }
        // Cargador: cuerpo escalonado + baseplate inferior.
        AttachmentSlot::Mag => {
            bar(commands, 1.35, 0.25, 1.55, 0.22, line);
            bar(commands, 1.42, 0.55, 1.45, 1.55, dim);
            bar(commands, 1.25, 2.22, 1.85, 0.28, YELLOW);
            bar(commands, 1.42, 1.15, 1.45, 0.16, line);
        }
        // Culata: cantonera vertical + tirante superior e inferior.
        AttachmentSlot::Stock => {
            bar(commands, 0.45, 0.35, 0.34, 2.10, line);
            bar(commands, 0.78, 0.62, 2.95, 0.24, line);
            bar(commands, 0.78, 1.92, 1.95, 0.22, dim);
            bar(commands, 2.55, 0.78, 0.22, 1.32, YELLOW);
            bar(commands, 3.45, 0.62, 0.34, 0.82, YELLOW);
        }
    }
}

/// Vector de inclinación: hacia el cursor si hay puntero activo y lejos del
/// centro; si no, hacia el centro angular del sector activo.
pub fn tilt_target(pointer: Option<Vec2>, sector: usize, count: usize) -> Vec2 {
    match pointer {
        Some(v) if v.length_squared() > 1e-4 => v.clamp_length_max(1.0),
        _ => sector_dir(sector, count),
    }
}

fn weapon_of(spec: &Archetype, cycle: usize) -> Option<WeaponKind> {
    match spec.content {
        SlotContent::Weapons(ws) if !ws.is_empty() => Some(ws[cycle % ws.len()]),
        _ => None,
    }
}

fn slot_for_grip(grip: Option<&GripState>) -> usize {
    let Some(grip) = grip else { return 0 };
    if grip.unarmed {
        return ARCHETYPES.iter().position(|a| a.content == SlotContent::EmptyHands).unwrap_or(0);
    }
    ARCHETYPES
        .iter()
        .position(|a| matches!(a.content, SlotContent::Weapons(ws) if ws.contains(&grip.kind)))
        .unwrap_or(0)
}

/// Indicadores de armas múltiples en un arquetipo (`• • •`).
pub fn bullet_row(_active: usize, total: usize) -> String {
    if total <= 1 {
        return String::new();
    }
    (0..total.min(8)).map(|_| "•").collect::<Vec<_>>().join(" ")
}

// --- Material WGSL ----------------------------------------------------------

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
struct WeaponWheelMaterial {
    /// x = apertura, y = sacudida/error
    #[uniform(0)]
    anim: Vec4,
    /// x = sectores, y = máscara de vacíos, z = seleccionado, w = máscara de bloqueados
    #[uniform(1)]
    layout: Vec4,
    #[uniform(2)]
    hot_a: Vec4,
    #[uniform(3)]
    hot_b: Vec4,
    #[uniform(4)]
    hot_c: Vec4,
    #[uniform(5)]
    hot_d: Vec4,
    /// x = ángulo del puntero, y = puntero visible
    #[uniform(6)]
    cursor: Vec4,
    /// x, y = inclinación, z = fuerza del hundimiento
    #[uniform(7)]
    tilt: Vec4,
}

impl UiMaterial for WeaponWheelMaterial {
    fn fragment_shader() -> ShaderRef {
        "ui/weapon_wheel.wesl".into()
    }
}

// --- Estado -----------------------------------------------------------------

#[derive(Component)]
struct WheelRoot;

struct LabelEntities {
    group: Entity,
    name: Entity,
    weapon: Entity,
    ammo: Entity,
    status: Entity,
    icon_prev: Entity,
    icon_curr: Entity,
    icon_next: Entity,
}

struct CrossSlotEntities {
    group: Entity,
    title: Entity,
    sub: Entity,
    lines: Vec<Entity>,
}

struct BarEntities {
    fill: Entity,
    value: Entity,
    delta: Entity,
}

#[derive(Resource)]
struct WheelUi {
    material: Handle<WeaponWheelMaterial>,
    hub: Entity,
    bull: Entity,
    kicker: Entity,
    name: Entity,
    mag: Entity,
    reserve: Entity,
    status: Entity,
    icons: [Handle<Image>; 4],
    labels: Vec<LabelEntities>,
    slots: Vec<CrossSlotEntities>,
    bars: Vec<BarEntities>,
    reveal: BakedCurve,
}

fn weapon_icon_path(kind: WeaponKind) -> &'static str {
    match kind {
        WeaponKind::Launcher => "ui/launcher.png",
        WeaponKind::Rifle => "ui/rifle.png",
        WeaponKind::Pistol => "ui/pistol.png",
        WeaponKind::Sniper => "ui/sniper.png",
    }
}

/// Busca el índice del arquetipo anterior (`dir < 0`) o siguiente (`dir > 0`)
/// que contenga al menos un arma.
fn step_weapon_slot(from: usize, dir: i32) -> usize {
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    if count == 0 {
        return 0;
    }
    let step = if dir >= 0 { 1i32 } else { -1i32 };
    for offset in 1..=count {
        let idx = (from as i32 + step * offset as i32).rem_euclid(count as i32) as usize;
        if let SlotContent::Weapons(ws) = ARCHETYPES[idx].content
            && !ws.is_empty()
        {
            return idx;
        }
    }
    from.min(count - 1)
}

/// Arma anterior (`dir < 0`) o siguiente (`dir > 0`) para los fantasmas:
/// si el arquetipo actual tiene varias armas, usa las de ese arquetipo; si no,
/// usa la de los arquetipos con arma vecinos.
fn neighbor_weapon(slot: usize, cycles: &[usize; MAX_SLOTS], dir: i32) -> Option<WeaponKind> {
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    if count == 0 {
        return None;
    }
    let idx = slot.min(count - 1);
    if let SlotContent::Weapons(ws) = ARCHETYPES[idx].content
        && ws.len() > 1
    {
        let next = (cycles[idx] as i32 + dir.signum()).rem_euclid(ws.len() as i32) as usize;
        return Some(ws[next]);
    }
    let other = step_weapon_slot(idx, dir);
    if let SlotContent::Weapons(ws) = ARCHETYPES[other].content
        && !ws.is_empty()
    {
        let c = cycles[other] % ws.len();
        return Some(ws[c]);
    }
    None
}

fn sync_wheel_open(wheel: Res<WheelState>, wheel_open: Option<ResMut<crate::weapon::WeaponWheelOpen>>) {
    if let Some(mut open) = wheel_open
        && open.0 != wheel.open
    {
        open.0 = wheel.open;
    }
}

#[derive(Resource)]
struct WheelState {
    open: bool,
    closing: bool,
    root: Option<Entity>,
    saved_grab: Option<CursorGrabMode>,
    cursor_pos: Option<Vec2>,
    pointer: Vec2,
    pointer_active: bool,
    slot: usize,
    cycles: [usize; MAX_SLOTS],
    opened_secs: f32,
    visual_t: f32,
    tab_hold_active: bool,
    tab_down: bool,
    demo: bool,
    hovered_slot: Option<usize>,
    focus_slot: usize,
    pad_focus: bool,
    scroll_override: bool,
    last_sector: usize,
    open_spring: FloatSpring,
    error: FloatSpring,
    hot: [FloatSpring; MAX_SLOTS],
    tilt_x: FloatSpring,
    tilt_y: FloatSpring,
    slot_springs: [FloatSpring; 5],
    stat_springs: [FloatSpring; 4],
}

impl Default for WheelState {
    fn default() -> Self {
        Self {
            open: false,
            closing: false,
            root: None,
            saved_grab: None,
            cursor_pos: None,
            pointer: Vec2::new(0.0, -1.0),
            pointer_active: false,
            slot: 0,
            cycles: [0; MAX_SLOTS],
            opened_secs: 0.0,
            visual_t: 0.0,
            tab_hold_active: false,
            tab_down: false,
            demo: false,
            hovered_slot: None,
            focus_slot: 0,
            pad_focus: false,
            scroll_override: false,
            last_sector: 0,
            open_spring: FloatSpring::new(0.0),
            error: FloatSpring::new(0.0),
            hot: std::array::from_fn(|_| FloatSpring::new(0.0)),
            tilt_x: FloatSpring::new(0.0),
            tilt_y: FloatSpring::new(0.0),
            slot_springs: std::array::from_fn(|_| FloatSpring::new(0.0)),
            stat_springs: std::array::from_fn(|_| FloatSpring::new(0.0)),
        }
    }
}

pub struct WeaponWheelPlugin;

impl Plugin for WeaponWheelPlugin {
    fn build(&self, app: &mut App) {
        ensure_message::<SelectWeapon>(app);
        ensure_message::<Notice>(app);
        ensure_message::<MouseWheel>(app);
        ensure_message::<CursorMoved>(app);
        app.init_resource::<WheelState>()
            .add_plugins(UiMaterialPlugin::<WeaponWheelMaterial>::default())
            .add_systems(Startup, spawn_wheel)
            .add_systems(
                Update,
                (
                    toggle_wheel,
                    sync_wheel_open.after(toggle_wheel),
                    spin_wheel.after(toggle_wheel),
                    update_wheel_ui.after(spin_wheel),
                ),
            );
    }
}

fn ensure_message<T: Message>(app: &mut App) {
    if !app.world().contains_resource::<Messages<T>>() {
        app.add_message::<T>();
    }
}

// --- Colores -----------------------------------------------------------------

const YELLOW: Color = Color::srgb(1.0, 0.824, 0.247);
const PALE: Color = Color::srgb(1.0, 0.953, 0.776);
const SOFT: Color = Color::srgb(0.913, 0.784, 0.451);
const MUTED: Color = Color::srgb(0.58, 0.49, 0.29);
const PLUS: Color = Color::srgb(1.0, 0.93, 0.50);
const MINUS: Color = Color::srgb(1.0, 0.56, 0.22);
const PANEL: Color = Color::srgba(0.030, 0.024, 0.010, 0.66);
const LABEL_BG: Color = Color::NONE;
const HAIRLINE: Color = Color::srgba(1.0, 0.824, 0.247, 0.24);
const AMBER: Color = Color::srgb(1.0, 0.72, 0.28);
const RED: Color = Color::srgb(0.98, 0.46, 0.22);
const BULL_BADGE: Color = Color::srgba(1.0, 0.824, 0.247, 0.97);
const BULL_EDGE: Color = Color::srgba(0.16, 0.11, 0.02, 0.92);

/// Texto escalable con la dimensión menor de la ventana (`vmin`).
fn wheel_text(s: &str, size_vmin: f32, color: Color) -> (Text, TextFont, TextColor) {
    (
        Text::new(s),
        TextFont { font_size: bevy::text::FontSize::VMin(size_vmin), ..default() },
        TextColor(color),
    )
}

/// Ancho de la etiqueta de sector (vmin) para que no se pisen entre sí.
fn label_width_vmin(count: usize) -> f32 {
    let chord = 2.0 * (LABEL_RADIUS * 50.0) * (std::f32::consts::PI / count.max(1) as f32).sin();
    (chord * 0.88).clamp(14.0, 25.0)
}

// --- Spawn -------------------------------------------------------------------

fn spawn_wheel(
    mut commands: Commands,
    mut materials: ResMut<Assets<WeaponWheelMaterial>>,
    asset_server: Res<AssetServer>,
    mut wheel: ResMut<WheelState>,
) {
    let icons = [
        asset_server.load(weapon_icon_path(WeaponKind::Launcher)),
        asset_server.load(weapon_icon_path(WeaponKind::Rifle)),
        asset_server.load(weapon_icon_path(WeaponKind::Pistol)),
        asset_server.load(weapon_icon_path(WeaponKind::Sniper)),
    ];
    let toro = asset_server.load(BULL_ASSET_PATH);
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    let material = materials.add(WeaponWheelMaterial {
        anim: Vec4::ZERO,
        layout: Vec4::new(count as f32, 0.0, 0.0, 0.0),
        hot_a: Vec4::ZERO,
        hot_b: Vec4::ZERO,
        hot_c: Vec4::ZERO,
        hot_d: Vec4::ZERO,
        cursor: Vec4::ZERO,
        tilt: Vec4::new(0.0, 0.0, SAG_STRENGTH, 0.0),
    });
    let root = commands
        .spawn((
            WheelRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            ZIndex(80),
            Visibility::Hidden,
        ))
        .id();
    commands.spawn((
        MaterialNode(material.clone()),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        UiTransform::IDENTITY,
        ChildOf(root),
    ));

    // Vacío central: 60vmin de diámetro, velo muy ligero y borde fino.
    let hub = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::VMin(60.0),
                height: Val::VMin(60.0),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                border: UiRect::all(Val::VMin(0.16)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::VMin(2.4),
                padding: UiRect::axes(Val::VMin(4.0), Val::VMin(4.0)),
                ..default()
            },
            UiTransform { translation: Val2::new(Val::Percent(-50.0), Val::Percent(-50.0)), ..default() },
            BackgroundColor(PANEL),
            BorderColor::all(Color::srgba(1.0, 0.824, 0.247, 0.34)),
            ChildOf(root),
        ))
        .id();
    // Emblema del toro de Osborne: 12 en punto del hub, encima de la info.
    let bull = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::VMin(BULL_TOP_VMIN),
                width: Val::VMin(BULL_BADGE_W_VMIN),
                height: Val::VMin(BULL_BADGE_H_VMIN),
                border: UiRect::all(Val::VMin(0.24)),
                border_radius: BorderRadius::all(Val::VMin(2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTransform { translation: Val2::new(Val::Percent(-50.0), Val::Percent(0.0)), ..default() },
            BackgroundColor(BULL_BADGE),
            BorderColor::all(BULL_EDGE),
            ChildOf(hub),
        ))
        .id();
    commands.spawn((
        ImageNode { image: toro, color: Color::WHITE, ..default() },
        Node { width: Val::VMin(BULL_W_VMIN), height: Val::VMin(BULL_H_VMIN), ..default() },
        ChildOf(bull),
    ));
    let header = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::VMin(0.4),
                ..default()
            },
            ChildOf(hub),
        ))
        .id();
    let kicker = commands.spawn((wheel_text("", 0.01, Color::NONE), Visibility::Hidden, ChildOf(header))).id();
    let name = commands.spawn((wheel_text("", 1.25, SOFT), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(header))).id();
    let ammo_row = commands
        .spawn((
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Baseline, column_gap: Val::VMin(0.9), ..default() },
            ChildOf(header),
        ))
        .id();
    let mag = commands.spawn((wheel_text("", 4.8, PALE), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(ammo_row))).id();
    let reserve = commands.spawn((wheel_text("", 1.8, MUTED), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(ammo_row))).id();
    let status = commands.spawn((wheel_text("", 0.01, Color::NONE), Visibility::Hidden, ChildOf(header))).id();

    // 4 barras abstractas puras: sin palabras, solo línea + relleno + valor.
    let bars_box = commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, row_gap: Val::VMin(1.25), align_items: AlignItems::Center, ..default() },
            ChildOf(hub),
        ))
        .id();
    let mut bars = Vec::with_capacity(4);
    for _ in 0..4 {
        let row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(1.0),
                    ..default()
                },
                ChildOf(bars_box),
            ))
            .id();
        commands.spawn((
            Node {
                width: Val::VMin(0.55),
                height: Val::VMin(0.55),
                border_radius: BorderRadius::all(Val::VMin(0.3)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.824, 0.247, 0.55)),
            ChildOf(row),
        ));
        let track = commands
            .spawn((
                Node {
                    width: Val::VMin(24.0),
                    height: Val::VMin(0.45),
                    border_radius: BorderRadius::all(Val::VMin(0.25)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.824, 0.247, 0.16)),
                ChildOf(row),
            ))
            .id();
        let fill = commands
            .spawn((
                Node {
                    width: Val::Percent(50.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::VMin(0.25)),
                    ..default()
                },
                BackgroundColor(YELLOW),
                ChildOf(track),
            ))
            .id();
        let value = commands.spawn((
            wheel_text("", 1.1, MUTED),
            TextLayout::linebreak(LineBreak::NoWrap),
            Node { width: Val::VMin(3.2), ..default() },
            ChildOf(row),
        )).id();
        let delta = commands.spawn((
            wheel_text("", 1.1, SOFT),
            TextLayout::linebreak(LineBreak::NoWrap),
            Node { width: Val::VMin(3.6), ..default() },
            ChildOf(row),
        )).id();
        bars.push(BarEntities { fill, value, delta });
    }

    // Marcas abstractas de los arquetipos (sin cajas de fondo ni prosa).
    let label_w = label_width_vmin(count);
    let mut labels = Vec::with_capacity(MAX_SLOTS);
    for _ in 0..MAX_SLOTS {
        let group = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::VMin(label_w),
                    height: Val::VMin(LABEL_H_VMIN),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::VMin(0.45),
                    ..default()
                },
                UiTransform::IDENTITY,
                Visibility::Hidden,
                BackgroundColor(LABEL_BG),
                ChildOf(root),
            ))
            .id();
        let icon_row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::VMin(0.45),
                    ..default()
                },
                ChildOf(group),
            ))
            .id();
        let ghost_col = Color::srgba(1.0, 0.85, 0.45, 0.22);
        let icon_prev = commands
            .spawn((
                ImageNode { image: icons[WeaponKind::Sniper.index()].clone(), color: ghost_col, ..default() },
                Node { width: Val::VMin(3.4), height: Val::VMin(3.4), ..default() },
                Visibility::Hidden,
                ChildOf(icon_row),
            ))
            .id();
        let icon_curr = commands
            .spawn((
                ImageNode { image: icons[WeaponKind::Pistol.index()].clone(), color: PALE, ..default() },
                Node { width: Val::VMin(5.8), height: Val::VMin(5.8), ..default() },
                Visibility::Hidden,
                ChildOf(icon_row),
            ))
            .id();
        let icon_next = commands
            .spawn((
                ImageNode { image: icons[WeaponKind::Rifle.index()].clone(), color: ghost_col, ..default() },
                Node { width: Val::VMin(3.4), height: Val::VMin(3.4), ..default() },
                Visibility::Hidden,
                ChildOf(icon_row),
            ))
            .id();
        let name = commands.spawn((wheel_text("", 1.0, SOFT), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(group))).id();
        let weapon = commands.spawn((wheel_text("", 1.5, PALE), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(group))).id();
        let ammo = commands.spawn((wheel_text("", 0.95, YELLOW), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(group))).id();
        let status = commands.spawn((wheel_text("", 0.01, Color::NONE), Visibility::Hidden, ChildOf(group))).id();
        labels.push(LabelEntities { group, name, weapon, ammo, status, icon_prev, icon_curr, icon_next });
    }

    // Fila horizontal de 5 ranuras de accesorios dentro del círculo central:
    // Mirilla · Boca · Barril · Cargador · Culata (logo vectorial + 5 puntos).
    let mut slots = Vec::with_capacity(5);
    for slot in AttachmentSlot::ALL {
        let group = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::VMin(DOCK_W_VMIN),
                    height: Val::VMin(DOCK_H_VMIN),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::VMin(0.45),
                    border: UiRect::bottom(Val::VMin(0.20)),
                    ..default()
                },
                UiTransform::IDENTITY,
                BackgroundColor(Color::NONE),
                BorderColor::all(HAIRLINE),
                ChildOf(root),
            ))
            .id();
        spawn_slot_logo(&mut commands, slot, group);
        let title = commands.spawn((wheel_text("", 1.25, YELLOW), TextLayout::linebreak(LineBreak::NoWrap), ChildOf(group))).id();
        let sub = commands.spawn((wheel_text("", 0.01, Color::NONE), Visibility::Hidden, ChildOf(group))).id();
        let mut lines = Vec::with_capacity(4);
        for _ in 0..4 {
            lines.push(commands.spawn((wheel_text("", 0.01, Color::NONE), Visibility::Hidden, ChildOf(group))).id());
        }
        slots.push(CrossSlotEntities { group, title, sub, lines });
    }

    wheel.root = Some(root);
    commands.insert_resource(WheelUi {
        material,
        hub,
        bull,
        kicker,
        name,
        mag,
        reserve,
        status,
        icons,
        labels,
        slots,
        bars,
        reveal: BakedCurve::preset(FeelCurveKind::OvershootSnap, 0.0, 0.0),
    });
}

// --- Entrada: abrir / cerrar / confirmar ------------------------------------

fn demo_mode() -> bool {
    std::env::var_os("OC_WEAPON_WHEEL_DEMO").is_some()
}

#[derive(SystemParam)]
struct WheelGates<'w> {
    menu: Option<Res<'w, crate::menu::Menu>>,
    paused: Option<Res<'w, crate::hud::Paused>>,
    driving: Option<Res<'w, crate::player::Driving>>,
}

#[allow(clippy::too_many_arguments)]
fn toggle_wheel(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gates: WheelGates,
    ammo: Option<Res<Ammo>>,
    grip: Option<Res<GripState>>,
    real_time: Res<Time<Real>>,
    pads: Query<&Gamepad>,
    mut wheel: ResMut<WheelState>,
    mut moved: MessageReader<CursorMoved>,
    (mut selects, mut notice): (MessageWriter<SelectWeapon>, MessageWriter<Notice>),
    mut primary: Query<(&mut CursorOptions, &Window), With<PrimaryWindow>>,
    mut vis: Query<&mut Visibility, With<WheelRoot>>,
    sfx: Option<Res<SoundBank>>,
    mut commands: Commands,
    mut auto_opened: Local<bool>,
) {
    for ev in moved.read() {
        wheel.cursor_pos = Some(ev.position);
    }
    let menu_open = gates.menu.as_ref().is_some_and(|m| m.is_open());
    let blocked = menu_open
        || gates.paused.as_ref().is_some_and(|p| p.active)
        || gates.driving.as_ref().is_some_and(|d| d.0.is_some());
    if blocked {
        if wheel.open {
            close_wheel(&mut wheel, menu_open, &mut primary, &mut vis, true);
        }
        return;
    }

    let demo = demo_mode();
    let auto = (std::env::var_os("OC_WEAPON_WHEEL").is_some() || demo) && !*auto_opened;
    if auto {
        *auto_opened = true;
    }
    let tab_pressed = keys.just_pressed(KeyCode::Tab);
    let tab_released = keys.just_released(KeyCode::Tab);
    let pad = pads.iter().next();
    let pad_select = pad.is_some_and(|p| p.just_pressed(GamepadButton::Select));
    let pad_start = pad.is_some_and(|p| p.just_pressed(GamepadButton::South) || p.just_pressed(GamepadButton::Start));
    let pad_cancel = pad.is_some_and(|p| p.just_pressed(GamepadButton::East));

    if !wheel.open && (tab_pressed || pad_select || auto) {
        let Ok((mut c, _)) = primary.single_mut() else { return };
        wheel.saved_grab = Some(c.grab_mode);
        c.grab_mode = CursorGrabMode::None;
        c.visible = true;
        wheel.open = true;
        wheel.closing = false;
        wheel.demo = demo;
        wheel.opened_secs = real_time.elapsed_secs();
        wheel.visual_t = 0.0;
        wheel.tab_hold_active = tab_pressed && !pad_select && !auto;
        wheel.tab_down = wheel.tab_hold_active;
        wheel.pointer_active = false;
        wheel.hovered_slot = None;
        wheel.pad_focus = false;
        wheel.scroll_override = false;
        wheel.focus_slot = 0;
        wheel.cycles = [0; MAX_SLOTS];
        wheel.open_spring.reset(0.0);
        wheel.error.reset(0.0);
        wheel.tilt_x.reset(0.0);
        wheel.tilt_y.reset(0.0);
        for spring in &mut wheel.hot {
            spring.reset(0.0);
        }
        for spring in &mut wheel.slot_springs {
            spring.reset(0.0);
        }
        let initial = slot_for_grip(grip.as_deref());
        wheel.slot = initial;
        wheel.last_sector = initial;
        wheel.pointer = sector_dir(initial, ARCHETYPES.len().min(MAX_SLOTS));
        if let Some(root) = wheel.root
            && let Ok(mut v) = vis.get_mut(root)
        {
            *v = Visibility::Inherited;
        }
        return;
    }
    if !wheel.open {
        return;
    }

    // Flick / hold-to-open con Tab: soltar tras mantener equipa al instante;
    // un toque corto deja la rueda en modo toggle.
    let elapsed = (real_time.elapsed_secs() - wheel.opened_secs).max(0.0);
    if wheel.tab_hold_active && tab_released {
        wheel.tab_hold_active = false;
        wheel.tab_down = false;
        if elapsed >= FLICK_HOLD_S {
            let close = confirm_selected(&mut wheel, &ammo, &mut selects, &mut notice, &sfx, &mut commands);
            if close {
                close_wheel(&mut wheel, menu_open, &mut primary, &mut vis, false);
            }
            return;
        }
    }
    if wheel.demo {
        return;
    }
    let inside_hub = wheel.cursor_pos.is_some_and(|pos| {
        let (center, half) = hub_geometry(primary.single().ok().map(|(_, w)| w));
        in_hub(pos, center, half)
    });
    let want_confirm = (tab_pressed && !wheel.tab_hold_active)
        || (mouse.just_pressed(MouseButton::Left) && !inside_hub)
        || pad_start
        || pad_select;
    let want_cancel = keys.just_pressed(KeyCode::Escape) || pad_cancel;

    if want_cancel {
        close_wheel(&mut wheel, menu_open, &mut primary, &mut vis, false);
        return;
    }
    if want_confirm {
        let close = confirm_selected(&mut wheel, &ammo, &mut selects, &mut notice, &sfx, &mut commands);
        if close {
            close_wheel(&mut wheel, menu_open, &mut primary, &mut vis, false);
        }
    }
}

/// Confirma el arquetipo seleccionado. Devuelve `true` si hay que cerrar.
fn confirm_selected(
    wheel: &mut WheelState,
    ammo: &Option<Res<Ammo>>,
    selects: &mut MessageWriter<SelectWeapon>,
    notice: &mut MessageWriter<Notice>,
    sfx: &Option<Res<SoundBank>>,
    commands: &mut Commands,
) -> bool {
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    let index = wheel.slot.min(count.saturating_sub(1));
    let spec = &ARCHETYPES[index];
    match spec.content {
        SlotContent::Vacant => false,
        SlotContent::EmptyHands => {
            selects.write(SelectWeapon(None));
            true
        }
        SlotContent::Weapons(ws) if !ws.is_empty() => {
            let kind = ws[wheel.cycles[index.min(MAX_SLOTS - 1)] % ws.len()];
            let owned = ammo.as_ref().is_none_or(|a| a.owned[kind.index()]);
            if !owned {
                notice.write(Notice(format!("No tienes {}: cómpralo en la armería", kind.short_label().to_lowercase())));
                wheel.error.reset(1.0);
                if let Some(bank) = sfx {
                    bank.play(commands, Clip::WheelDenied, 0.5, 1.0);
                }
                false
            } else {
                selects.write(SelectWeapon(Some(kind)));
                true
            }
        }
        _ => false,
    }
}

fn close_wheel(
    wheel: &mut WheelState,
    menu_open: bool,
    cursor: &mut Query<(&mut CursorOptions, &Window), With<PrimaryWindow>>,
    vis: &mut Query<&mut Visibility, With<WheelRoot>>,
    immediate: bool,
) {
    wheel.open = false;
    wheel.tab_hold_active = false;
    wheel.tab_down = false;
    if immediate {
        wheel.closing = false;
        wheel.open_spring.reset(0.0);
        if let Some(root) = wheel.root
            && let Ok(mut v) = vis.get_mut(root)
        {
            *v = Visibility::Hidden;
        }
    } else {
        wheel.closing = true;
    }
    if !menu_open
        && let Ok((mut c, _)) = cursor.single_mut()
    {
        c.grab_mode = wheel.saved_grab.unwrap_or(CursorGrabMode::Locked);
        c.visible = false;
    }
    wheel.saved_grab = None;
}

// --- Entrada: selección, giro de armas y accesorios -------------------------

fn selected_weapon_kind(wheel: &WheelState) -> Option<WeaponKind> {
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    let index = wheel.slot.min(count.saturating_sub(1));
    weapon_of(&ARCHETYPES[index], wheel.cycles[index.min(MAX_SLOTS - 1)])
}

#[allow(clippy::too_many_arguments)]
fn spin_wheel(
    real_time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    settings: Option<Res<crate::settings::Settings>>,
    mut moved: MessageReader<CursorMoved>,
    mut wheel_msg: MessageReader<MouseWheel>,
    window: Query<&Window, With<PrimaryWindow>>,
    pads: Query<&Gamepad>,
    mut ammo: ResMut<Ammo>,
    mut attachments: Option<ResMut<Attachments>>,
    mut wheel: ResMut<WheelState>,
    sfx: Option<Res<SoundBank>>,
    mut commands: Commands,
) {
    for ev in moved.read() {
        wheel.cursor_pos = Some(ev.position);
        wheel.pad_focus = false;
    }
    let scroll: f32 = wheel_msg.read().map(|w| w.y).sum();
    if !wheel.open {
        return;
    }
    let count = ARCHETYPES.len().min(MAX_SLOTS);
    let (center, half) = hub_geometry(window.single().ok());
    let reduced = settings.as_ref().is_some_and(|s| s.reduced_motion);
    let sag = sag_strength(reduced);

    if wheel.demo {
        let t = (real_time.elapsed_secs() - wheel.opened_secs).max(0.0);
        wheel.slot = ((t * 0.85).floor() as usize) % count;
        wheel.pointer = sector_dir(wheel.slot, count);
        wheel.pointer_active = true;
        wheel.hovered_slot = Some((t * 0.40).floor() as usize % 4);
        wheel.last_sector = wheel.slot;
        return;
    }

    // Cursor: el ángulo respecto al centro elige el sector y la dirección
    // (normalizada) inclina el hundimiento 2.5D.
    let mut pointer_input: Option<Vec2> = None;
    let mut mouse_used = false;
    let mut inside_hub = false;
    if let Some(pos) = wheel.cursor_pos {
        let off = pos - center;
        let len = off.length();
        inside_hub = in_hub(pos, center, half);
        if len > 20.0 {
            let theta = off.x.atan2(-off.y);
            // Dentro del círculo central, la detección de sectores exteriores se
            // APAGA por completo: el usuario puede elegir modificaciones sin peleas.
            if !inside_hub {
                let new_slot = sector_from_theta(theta, count);
                if new_slot != wheel.slot {
                    wheel.slot = new_slot;
                }
            }
            pointer_input = Some(off.normalize() * (len / 260.0).clamp(0.35, 1.0));
            mouse_used = true;
        }
        // Hover sobre las 5 ranuras de accesorios en fila horizontal dentro del centro.
        let card_half_w = half * DOCK_W_VMIN / 100.0;
        let card_half_h = half * DOCK_H_VMIN / 100.0;
        let mut hovered = None;
        if inside_hub {
            for i in 0..AttachmentSlot::ALL.len() {
                let p = center + cross_slot_position(i, half, 1.0, Vec2::new(wheel.tilt_x.value, wheel.tilt_y.value), sag, 0.0);
                let d = pos - p;
                if d.x.abs() <= card_half_w * 1.12 && d.y.abs() <= card_half_h * 1.25 {
                    hovered = Some(i);
                    break;
                }
            }
        }
        wheel.hovered_slot = hovered;
    } else {
        wheel.hovered_slot = None;
    }

    // Mando: stick izquierdo elige sector e inclina; cruceta navega/cierra accesorios.
    let mut pad_used = false;
    let mut dpad_pressed = false;
    let mando = gameplay::mando::Mando::first(pads.iter());
    let stick = mando.left_stick();
    if stick.length() > 0.08 {
        let v = Vec2::new(stick.x, -stick.y);
        let theta = v.x.atan2(-v.y);
        wheel.slot = sector_from_theta(theta, count);
        pointer_input = Some(v.clamp_length_max(1.0));
        pad_used = true;
        wheel.pointer_active = true;
        wheel.pad_focus = false;
    }
    if mando.just_pressed(GamepadButton::DPadRight) {
        wheel.focus_slot = (wheel.focus_slot + 1) % AttachmentSlot::ALL.len();
        wheel.pad_focus = true;
        dpad_pressed = true;
    }
    if mando.just_pressed(GamepadButton::DPadLeft) {
        wheel.focus_slot = (wheel.focus_slot + AttachmentSlot::ALL.len() - 1) % AttachmentSlot::ALL.len();
        wheel.pad_focus = true;
        dpad_pressed = true;
    }
    if mando.just_pressed(GamepadButton::DPadUp) {
        wheel.pad_focus = true;
        dpad_pressed = true;
        if let Some(kind) = selected_weapon_kind(&wheel) {
            let slot = AttachmentSlot::ALL[wheel.focus_slot];
            cycle_attachment(&mut attachments, &mut ammo, kind, slot, 1, &sfx, &mut commands);
        }
    }
    if mando.just_pressed(GamepadButton::DPadDown) {
        wheel.pad_focus = true;
        dpad_pressed = true;
        if let Some(kind) = selected_weapon_kind(&wheel) {
            let slot = AttachmentSlot::ALL[wheel.focus_slot];
            cycle_attachment(&mut attachments, &mut ammo, kind, slot, -1, &sfx, &mut commands);
        }
    }

    if let Some(p) = pointer_input {
        wheel.pointer = p;
        wheel.pointer_active = true;
    } else if !mouse_used && !pad_used {
        wheel.pointer = sector_dir(wheel.slot, count);
        wheel.pointer_active = false;
    }

    // Rueda del ratón:
    // - Si el cursor está sobre una ranura de accesorio dentro del círculo central:
    //   cicla al instante entre sus 5 tipos (cambio en vivo).
    // - Si está en el anillo exterior: solo cicla armas dentro de ese arquetipo.
    let mut dir = 0i32;
    if keys.just_pressed(KeyCode::KeyQ) {
        dir -= 1;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        dir += 1;
    }
    if scroll.abs() > 1e-4 {
        dir += if scroll > 0.0 { 1 } else { -1 };
    }
    if dir != 0 {
        if let (Some(slot_idx), Some(kind)) = (wheel.hovered_slot, selected_weapon_kind(&wheel)) {
            let slot = AttachmentSlot::ALL[slot_idx.min(AttachmentSlot::ALL.len() - 1)];
            cycle_attachment(&mut attachments, &mut ammo, kind, slot, dir.signum(), &sfx, &mut commands);
        } else if !inside_hub {
            let idx = wheel.slot.min(count.saturating_sub(1));
            if let SlotContent::Weapons(ws) = ARCHETYPES[idx].content
                && ws.len() > 1
            {
                wheel.cycles[idx] = (wheel.cycles[idx] as i32 + dir.signum()).rem_euclid(ws.len() as i32) as usize;
                tick(&sfx, &mut commands, 0.35);
            }
        }
    }
    if dpad_pressed {
        wheel.pointer = sector_dir(wheel.slot, count);
        wheel.pointer_active = false;
    }

    // Clic derecho o izquierdo sobre una ranura activa: cicla su accesorio.
    if mouse.just_pressed(MouseButton::Right)
        || (mouse.just_pressed(MouseButton::Left) && wheel.hovered_slot.is_some())
    {
        let slot_idx = wheel.hovered_slot.or(if wheel.pad_focus { Some(wheel.focus_slot) } else { None });
        if let (Some(idx), Some(kind)) = (slot_idx, selected_weapon_kind(&wheel)) {
            let slot = AttachmentSlot::ALL[idx.min(AttachmentSlot::ALL.len() - 1)];
            cycle_attachment(&mut attachments, &mut ammo, kind, slot, 1, &sfx, &mut commands);
        }
    }

    // Tick al cambiar de sector.
    if wheel.slot != wheel.last_sector {
        wheel.last_sector = wheel.slot;
        wheel.pointer = sector_dir(wheel.slot, count);
        tick(&sfx, &mut commands, 0.20);
    }
}

fn tick(sfx: &Option<Res<SoundBank>>, commands: &mut Commands, volume: f32) {
    if let Some(bank) = sfx {
        bank.play(commands, Clip::WheelTick, volume, 1.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn cycle_attachment(
    attachments: &mut Option<ResMut<Attachments>>,
    ammo: &mut Ammo,
    kind: WeaponKind,
    slot: AttachmentSlot,
    dir: i32,
    sfx: &Option<Res<SoundBank>>,
    commands: &mut Commands,
) {
    let Some(att) = attachments.as_deref_mut() else { return };
    if let Some(_id) = att.cycle_slot(kind, slot, dir, ammo) {
        let speed = match slot {
            AttachmentSlot::Optic => 1.28,
            AttachmentSlot::Muzzle => 1.08,
            AttachmentSlot::Barrel => 0.94,
            AttachmentSlot::Mag => 0.82,
            AttachmentSlot::Stock => 0.72,
        };
        if let Some(bank) = sfx {
            bank.play(commands, Clip::WheelClack, 0.5, speed);
        }
    }
}

// --- Actualización visual ----------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn update_wheel_ui(
    mut wheel: ResMut<WheelState>,
    ui: Res<WheelUi>,
    ammo: Res<Ammo>,
    attachments: Option<Res<Attachments>>,
    grip: Option<Res<GripState>>,
    settings: Option<Res<crate::settings::Settings>>,
    real_time: Res<Time<Real>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut materials: ResMut<Assets<WeaponWheelMaterial>>,
    mut transforms: Query<&mut UiTransform>,
    mut texts: Query<&mut Text>,
    mut colors: Query<&mut TextColor>,
    mut vis: Query<&mut Visibility>,
    mut backgrounds: Query<&mut BackgroundColor>,
    mut nodes: Query<&mut Node>,
    mut images: Query<&mut ImageNode>,
) {
    if !wheel.open && !wheel.closing {
        return;
    }
    let dt = real_time.delta_secs().clamp(0.0, 0.05);
    let reduced = settings.as_ref().is_some_and(|s| s.reduced_motion);
    let sag = sag_strength(reduced);
    let count = ARCHETYPES.len().min(MAX_SLOTS);

    // Muelles: apertura (ζ 0.72 al abrir, ζ 0.95 al cerrar), calor por sector,
    // error/sacudida, inclinación 2.5D, expansión de ranuras y microbarras.
    let open_target = if wheel.open { 1.0 } else { 0.0 };
    let open_damping = if wheel.open { 0.72 } else { 0.95 };
    wheel.open_spring.step(open_target, 11.0, open_damping, dt);
    if wheel.open {
        wheel.visual_t += dt;
    }
    if wheel.closing && wheel.open_spring.value.abs() < 0.02 && wheel.open_spring.velocity.abs() < 0.08 {
        wheel.closing = false;
        wheel.open_spring.reset(0.0);
        if let Some(root) = wheel.root
            && let Ok(mut v) = vis.get_mut(root)
        {
            *v = Visibility::Hidden;
        }
        return;
    }
    wheel.error.step(0.0, 12.0, 0.35, dt);
    let wobble = if reduced { 0.0 } else { wheel.error.value };

    let tilt_goal = if wheel.open && !reduced { wheel.pointer } else { Vec2::ZERO };
    wheel.tilt_x.step(tilt_goal.x, 14.5, 0.78, dt);
    wheel.tilt_y.step(tilt_goal.y, 14.5, 0.78, dt);
    let tilt = if reduced { Vec2::ZERO } else { Vec2::new(wheel.tilt_x.value, wheel.tilt_y.value) };

    let is_open = wheel.open;
    let selected_slot = wheel.slot;
    let hovered = wheel.hovered_slot;
    for (i, spring) in wheel.hot.iter_mut().enumerate() {
        let target = if is_open && i == selected_slot { 1.0 } else { 0.0 };
        spring.step(target, 20.0, 0.70, dt);
    }
    let pad_focus = wheel.pad_focus;
    let focus_slot = wheel.focus_slot;
    for (i, spring) in wheel.slot_springs.iter_mut().enumerate() {
        let target = if is_open && (hovered == Some(i) || (pad_focus && focus_slot == i)) { 1.0 } else { 0.0 };
        spring.step(target, 17.0, 0.75, dt);
    }

    let selected_kind = selected_weapon_kind(&wheel);
    let stat_kind = selected_kind.or(grip.as_ref().map(|g| g.kind)).unwrap_or(WeaponKind::Pistol);
    let loadout = attachments.as_ref().map(|a| &a.0);
    let current_mods = loadout.map_or(AttachmentMods::NEUTRAL, |l| l.mods_for(stat_kind));
    let hovered_active = wheel
        .hovered_slot
        .or(if pad_focus { Some(wheel.focus_slot) } else { None })
        .filter(|_| selected_kind.is_some());
    let preview: Option<(AttachmentId, AttachmentMods)> = match (hovered_active, loadout, selected_kind) {
        (Some(i), Some(l), Some(kind)) => {
            let slot = AttachmentSlot::ALL[i.min(AttachmentSlot::ALL.len() - 1)];
            let id = l.peek_next(kind, slot);
            let mods = l.mods_preview(kind, slot, id);
            Some((id, mods))
        }
        _ => None,
    };
    let stats_goal = weapon_stats(stat_kind, preview.as_ref().map_or(current_mods, |(_, m)| *m));
    let stats_base = weapon_stats(stat_kind, current_mods);
    let goals = [stats_goal.damage, stats_goal.cadence, stats_goal.precision, stats_goal.handling];
    let base_vals = [stats_base.damage, stats_base.cadence, stats_base.precision, stats_base.handling];
    for (i, spring) in wheel.stat_springs.iter_mut().enumerate() {
        spring.step(goals[i], 14.0, 0.80, dt);
    }

    // Visibilidad raíz.
    if let Some(root) = wheel.root
        && let Ok(mut v) = vis.get_mut(root)
    {
        *v = if wheel.open || wheel.closing { Visibility::Inherited } else { Visibility::Hidden };
    }

    // --- material WGSL ---
    let empty_mask = ARCHETYPES
        .iter()
        .take(MAX_SLOTS)
        .enumerate()
        .filter(|(_, a)| a.content == SlotContent::Vacant)
        .fold(0u32, |mask, (i, _)| mask | (1 << i));
    let locked_mask = ARCHETYPES
        .iter()
        .take(MAX_SLOTS)
        .enumerate()
        .filter(|(i, a)| match a.content {
            SlotContent::Weapons(ws) if !ws.is_empty() => {
                let kind = ws[wheel.cycles[(*i).min(MAX_SLOTS - 1)] % ws.len()];
                !ammo.owned[kind.index()]
            }
            _ => false,
        })
        .fold(0u32, |mask, (i, _)| mask | (1 << i));
    if let Some(mut mat) = materials.get_mut(&ui.material) {
        mat.anim = Vec4::new(wheel.open_spring.value, wobble, 0.0, 0.0);
        mat.layout = Vec4::new(count as f32, empty_mask as f32, wheel.slot as f32, locked_mask as f32);
        mat.hot_a = Vec4::new(wheel.hot[0].value, wheel.hot[1].value, wheel.hot[2].value, wheel.hot[3].value);
        mat.hot_b = Vec4::new(wheel.hot[4].value, wheel.hot[5].value, wheel.hot[6].value, wheel.hot[7].value);
        mat.hot_c = Vec4::new(wheel.hot[8].value, wheel.hot[9].value, wheel.hot[10].value, wheel.hot[11].value);
        mat.hot_d = Vec4::new(wheel.hot[12].value, wheel.hot[13].value, wheel.hot[14].value, wheel.hot[15].value);
        let theta = wheel.pointer.x.atan2(-wheel.pointer.y);
        mat.cursor = Vec4::new(theta, if wheel.pointer_active && wheel.open { 1.0 } else { 0.0 }, 0.0, 0.0);
        mat.tilt = Vec4::new(tilt.x, tilt.y, sag, 0.0);
    }

    let (win_w, win_h) = window.single().map_or((1920.0, 1080.0), |w| (w.width(), w.height()));
    let _min_dim = win_w.min(win_h);
    let open_val = wheel.open_spring.value.clamp(0.0, 1.35);
    // Misma escala 0.05 → 1.0 que el shader para no desalinear etiquetas ni ranuras.
    let open_scale = 0.05 + 0.95 * open_val;

    // --- centro abstracto: número + 4 barras puras + ranuras de accesorios ---
    let selected = &ARCHETYPES[wheel.slot.min(count.saturating_sub(1))];
    let ghost_tint = Color::srgba(1.0, 0.85, 0.45, 0.22);
    let set_icon = |images: &mut Query<&mut ImageNode>,
                    vis: &mut Query<&mut Visibility>,
                    entity: Entity,
                    kind: Option<WeaponKind>,
                    tint: Color| {
        if let Some(k) = kind {
            if let Ok(mut img) = images.get_mut(entity) {
                img.image = ui.icons[k.index()].clone();
                img.color = tint;
            }
            if let Ok(mut v) = vis.get_mut(entity) {
                *v = Visibility::Inherited;
            }
        } else if let Ok(mut v) = vis.get_mut(entity) {
            *v = Visibility::Hidden;
        }
    };
    set_text(&mut texts, ui.kicker, "");
    set_text(&mut texts, ui.status, "");
    match selected.content {
        SlotContent::Vacant => {
            set_text(&mut texts, ui.name, "");
            set_text(&mut texts, ui.mag, "—");
            set_color(&mut colors, ui.mag, MUTED);
            set_text(&mut texts, ui.reserve, "");
        }
        SlotContent::EmptyHands => {
            set_text(&mut texts, ui.name, "");
            set_text(&mut texts, ui.mag, "○");
            set_color(&mut colors, ui.mag, SOFT);
            set_text(&mut texts, ui.reserve, "");
        }
        SlotContent::Weapons(ws) if !ws.is_empty() => {
            let cycle = wheel.cycles[wheel.slot.min(MAX_SLOTS - 1)];
            let kind = ws[cycle % ws.len()];
            let locked = !ammo.owned[kind.index()];
            set_text(&mut texts, ui.name, &kind.short_label().to_uppercase());
            set_color(&mut colors, ui.name, if locked { MUTED } else { SOFT });
            if locked {
                set_text(&mut texts, ui.mag, "—");
                set_color(&mut colors, ui.mag, RED);
                set_text(&mut texts, ui.reserve, "");
            } else {
                let mag = ammo.mag[kind.index()];
                set_text(&mut texts, ui.mag, &mag.to_string());
                set_color(
                    &mut colors,
                    ui.mag,
                    if ammo.reloading.is_some_and(|(rk, _)| rk == kind) {
                        AMBER
                    } else if mag == 0 {
                        MINUS
                    } else {
                        PALE
                    },
                );
                let reserve = ammo.reserve[kind.index()];
                let r = if reserve >= MAX_RESERVE { "∞".to_string() } else { reserve.to_string() };
                set_text(&mut texts, ui.reserve, &format!("/ {r}"));
            }
        }
        _ => {}
    }
    let hover_boost = preview.is_some() as u8 as f32 * 0.04;
    // Todo se ancla en `Percent(50.0)` + `VMin` (inmune a `UiScale` y DPI):
    // `r = 1.0` en el shader equivale exactamente a `50vmin`.
    let hub_off_vmin = -tilt * (sag * 0.08) * open_scale * 50.0;
    if let Ok(mut node) = nodes.get_mut(ui.hub) {
        node.left = Val::Percent(50.0);
        node.top = Val::Percent(50.0);
        node.margin = UiRect {
            left: Val::VMin(hub_off_vmin.x),
            top: Val::VMin(hub_off_vmin.y),
            ..default()
        };
    }
    if let Ok(mut tf) = transforms.get_mut(ui.hub) {
        tf.translation = Val2::new(Val::Percent(-50.0), Val::Percent(-50.0));
        tf.scale = Vec2::splat((open_scale * (1.0 + hover_boost)).max(0.001));
    }
    // Toro de Osborne: aparece escalonado con el mismo muelle que las ranuras.
    let bull_t = ((wheel.visual_t - 0.04) / 0.24).clamp(0.0, 1.0);
    let bull_reveal = ui.reveal.sample(bull_t).clamp(0.0, 1.25);
    let bull_visible = bull_t > 0.001 && open_val > 0.01;
    if let Ok(mut v) = vis.get_mut(ui.bull) {
        *v = if bull_visible { Visibility::Inherited } else { Visibility::Hidden };
    }
    if let Ok(mut tf) = transforms.get_mut(ui.bull) {
        let pop = if reduced { bull_t } else { bull_reveal };
        tf.translation = Val2::new(Val::Percent(-50.0), Val::Percent(0.0));
        tf.scale = Vec2::splat((pop * (1.0 + hover_boost)).max(0.001));
    }
    for (i, bar) in ui.bars.iter().enumerate() {
        let v = wheel.stat_springs[i].value.clamp(0.0, 1.0);
        if let Ok(mut node) = nodes.get_mut(bar.fill) {
            node.width = Val::Percent(v * 100.0);
        }
        if let Ok(mut c) = colors.get_mut(bar.fill) {
            c.0 = if goals[i] >= base_vals[i] { YELLOW } else { MINUS };
        }
        set_text(&mut texts, bar.value, &format!("{:02.0}", (v * 100.0).round() as i32));
        set_color(&mut colors, bar.value, if preview.is_some() && goals[i] < base_vals[i] { MINUS } else { PALE });
        if preview.is_some() {
            let delta = (goals[i] - base_vals[i]) * 100.0;
            let good = delta >= 0.0;
            let text = if delta.abs() < 0.5 {
                "±0".to_string()
            } else {
                format!("{}{}", if good { "+" } else { "−" }, delta.abs().round() as i32)
            };
            set_text(&mut texts, bar.delta, &text);
            set_color(&mut colors, bar.delta, if good { PLUS } else { MINUS });
        } else {
            set_text(&mut texts, bar.delta, "—");
            set_color(&mut colors, bar.delta, MUTED);
        }
    }

    // --- etiquetas de los arquetipos ---
    let label_w = label_width_vmin(count);
    let label_h = LABEL_H_VMIN;
    for (i, label) in ui.labels.iter().enumerate() {
        if i >= count {
            if let Ok(mut v) = vis.get_mut(label.group) {
                *v = Visibility::Hidden;
            }
            continue;
        }
        if let Ok(mut node) = nodes.get_mut(label.group) {
            node.width = Val::VMin(label_w);
            node.height = Val::VMin(label_h);
        }
        let theta = sector_angle(i, count);
        let flat = Vec2::new(theta.sin(), -theta.cos()) * LABEL_RADIUS;
        let warped = project_25d(flat, tilt, sag);
        let off_vmin = warped * open_scale * 50.0;
        let delay = 0.05 + i as f32 * 0.035;
        let t = ((wheel.visual_t - delay) / 0.28).clamp(0.0, 1.0);
        let reveal = ui.reveal.sample(t).clamp(0.0, 1.3);
        let hot = wheel.hot[i].value.clamp(-0.1, 1.2);
        let visible = t > 0.001 && open_val > 0.01;
        if let Ok(mut v) = vis.get_mut(label.group) {
            *v = if visible { Visibility::Inherited } else { Visibility::Hidden };
        }
        if !visible {
            continue;
        }
        if let Ok(mut node) = nodes.get_mut(label.group) {
            node.left = Val::Percent(50.0);
            node.top = Val::Percent(50.0);
            node.margin = UiRect {
                left: Val::VMin(off_vmin.x),
                top: Val::VMin(off_vmin.y),
                ..default()
            };
        }
        if let Ok(mut tf) = transforms.get_mut(label.group) {
            tf.translation = Val2::new(Val::Percent(-50.0), Val::Percent(-50.0));
            tf.scale = Vec2::splat((reveal * (1.0 + 0.14 * hot)).max(0.001));
        }
        let spec = &ARCHETYPES[i];
        let selected_here = i == wheel.slot;
        let locked_here = match spec.content {
            SlotContent::Weapons(ws) if !ws.is_empty() => {
                let kind = ws[wheel.cycles[i.min(MAX_SLOTS - 1)] % ws.len()];
                !ammo.owned[kind.index()]
            }
            _ => false,
        };
        // Iconos en el segmento exterior: arma activa + fantasmas prev/next cuando procede.
        match spec.content {
            SlotContent::Weapons(ws) if !ws.is_empty() => {
                let cycle = wheel.cycles[i.min(MAX_SLOTS - 1)] % ws.len();
                let kind = ws[cycle];
                let curr_tint = if locked_here {
                    Color::srgba(0.98, 0.46, 0.22, 0.50)
                } else if selected_here {
                    Color::srgb(1.0, 0.96, 0.78)
                } else {
                    Color::srgba(1.0, 0.88, 0.52, 0.78)
                };
                set_icon(&mut images, &mut vis, label.icon_curr, Some(kind), curr_tint);
                let show_ghosts = ws.len() > 1;
                let prev_k = if show_ghosts { Some(ws[(cycle + ws.len() - 1) % ws.len()]) } else { None };
                let next_k = if show_ghosts { Some(ws[(cycle + 1) % ws.len()]) } else { None };
                set_icon(&mut images, &mut vis, label.icon_prev, prev_k, ghost_tint);
                set_icon(&mut images, &mut vis, label.icon_next, next_k, ghost_tint);
            }
            _ => {
                set_icon(&mut images, &mut vis, label.icon_prev, None, ghost_tint);
                set_icon(&mut images, &mut vis, label.icon_curr, None, ghost_tint);
                set_icon(&mut images, &mut vis, label.icon_next, None, ghost_tint);
            }
        }
        let (name_text, weapon_text, ammo_text) = match spec.content {
            SlotContent::Vacant => (String::new(), "—".to_string(), String::new()),
            SlotContent::EmptyHands => (String::new(), "○".to_string(), String::new()),
            SlotContent::Weapons(ws) if !ws.is_empty() => {
                let cycle = wheel.cycles[i.min(MAX_SLOTS - 1)] % ws.len();
                let kind = ws[cycle];
                let dots = if ws.len() > 1 {
                    format!(" {}", bullet_row(cycle, ws.len()))
                } else {
                    String::new()
                };
                if locked_here {
                    (format!("0{}", i + 1), String::new(), String::new())
                } else {
                    let mag = ammo.mag[kind.index()];
                    let cap = kind.magazine().max(1);
                    let blocks = ((mag as f32 / cap as f32) * 5.0).round().clamp(0.0, 5.0) as usize;
                    let bar: String = (0..5).map(|b| if b < blocks { '━' } else { '─' }).collect();
                    (dots, String::new(), bar)
                }
            }
            _ => (String::new(), String::new(), String::new()),
        };
        set_text(&mut texts, label.name, &name_text);
        set_text(&mut texts, label.weapon, &weapon_text);
        set_text(&mut texts, label.ammo, &ammo_text);
        set_text(&mut texts, label.status, "");
        let vacant = matches!(spec.content, SlotContent::Vacant);
        let name_col = if selected_here { YELLOW } else { MUTED };
        let weapon_col = if selected_here {
            PALE
        } else if vacant {
            Color::srgba(0.56, 0.48, 0.30, 0.45)
        } else if locked_here {
            RED
        } else {
            PALE
        };
        let ammo_col = if selected_here {
            YELLOW
        } else if vacant || locked_here {
            MUTED
        } else if let SlotContent::Weapons(ws) = spec.content
            && !ws.is_empty()
            && ammo.reloading.is_some_and(|(rk, _)| rk == ws[wheel.cycles[i.min(MAX_SLOTS - 1)] % ws.len()])
        {
            AMBER
        } else {
            Color::srgba(1.0, 0.824, 0.247, 0.50)
        };
        set_color(&mut colors, label.name, name_col);
        set_color(&mut colors, label.weapon, weapon_col);
        set_color(&mut colors, label.ammo, ammo_col);
    }

    // --- ranuras de accesorios en cruz ---
    for (i, entities) in ui.slots.iter().enumerate() {
        let slot = AttachmentSlot::ALL[i];
        let expand = wheel.slot_springs[i].value.max(0.0);
        let off_vmin = cross_slot_position(i, 50.0, open_scale, tilt, sag, expand);
        let delay = 0.05 + i as f32 * 0.015;
        let t = ((wheel.visual_t - delay) / 0.26).clamp(0.0, 1.0);
        let reveal = ui.reveal.sample(t).clamp(0.0, 1.3);
        let visible = t > 0.001 && open_val > 0.01;
        if let Ok(mut v) = vis.get_mut(entities.group) {
            *v = if visible { Visibility::Inherited } else { Visibility::Hidden };
        }
        if !visible {
            continue;
        }
        if let Ok(mut node) = nodes.get_mut(entities.group) {
            node.left = Val::Percent(50.0);
            node.top = Val::Percent(50.0);
            node.margin = UiRect {
                left: Val::VMin(off_vmin.x),
                top: Val::VMin(off_vmin.y),
                ..default()
            };
        }
        if let Ok(mut tf) = transforms.get_mut(entities.group) {
            tf.translation = Val2::new(Val::Percent(-50.0), Val::Percent(-50.0));
            tf.scale = Vec2::splat((reveal * (1.0 + 0.10 * expand)).max(0.001));
        }
        let focused = wheel.hovered_slot == Some(i) || (pad_focus && wheel.focus_slot == i);
        if let Ok(mut bg) = backgrounds.get_mut(entities.group) {
            bg.0 = Color::NONE;
        }
        if !slot.active_v1() {
            set_text(&mut texts, entities.title, "·");
            set_color(&mut colors, entities.title, Color::srgba(0.56, 0.48, 0.30, 0.38));
            set_text(&mut texts, entities.sub, "");
            for line in &entities.lines {
                set_text(&mut texts, *line, "");
            }
            continue;
        }
        let Some(kind) = selected_kind else {
            set_text(&mut texts, entities.title, "—");
            set_color(&mut colors, entities.title, Color::srgba(0.56, 0.48, 0.30, 0.38));
            set_text(&mut texts, entities.sub, "");
            for line in &entities.lines {
                set_text(&mut texts, *line, "");
            }
            continue;
        };
        let current_id = loadout.map_or(AttachmentId::default_for(slot), |l| l.get(kind, slot));
        let options = attachments_for(slot, kind);
        let pos = options.iter().position(|&id| id == current_id).map_or(0, |p| p);
        // 5 puntos/segmentos: ● activo, ○ restantes.
        let pips: String = (0..options.len())
            .map(|k| if k == pos { "●" } else { "○" })
            .collect::<Vec<_>>()
            .join(" ");
        set_text(&mut texts, entities.title, &pips);
        set_color(&mut colors, entities.title, if focused { YELLOW } else { SOFT });
        set_text(&mut texts, entities.sub, "");
        for line in &entities.lines {
            set_text(&mut texts, *line, "");
        }
    }
}

fn set_text(texts: &mut Query<&mut Text>, entity: Entity, value: &str) {
    if let Ok(mut t) = texts.get_mut(entity)
        && t.0 != value
    {
        t.0 = value.into();
    }
}

fn set_color(colors: &mut Query<&mut TextColor>, entity: Entity, value: Color) {
    if let Ok(mut c) = colors.get_mut(entity)
        && c.0 != value
    {
        c.0 = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::WindowResolution;
    use std::time::Duration;

    #[test]
    fn sector_mapping_adapts_to_any_archetype_count() {
        for count in [4usize, 8, 10, 12, 16, 20] {
            for i in 0..count {
                let a = sector_angle(i, count);
                assert_eq!(sector_from_theta(a, count), i, "count {count} sector {i}");
                // Un ángulo negativo equivalente también cae en el mismo sitio.
                assert_eq!(sector_from_theta(a - TAU, count), i);
            }
            // Reparto uniforme: todos los sectores reciben su mismo trozo de círculo.
            let mut seen = vec![0usize; count];
            for k in 0..count * 20 {
                let theta = (k as f32 + 0.5) / (count * 20) as f32 * TAU;
                seen[sector_from_theta(theta, count)] += 1;
            }
            assert!(seen.iter().all(|&n| n == 20), "count {count}: {seen:?}");
        }
        // 4 sectores quedan arriba, derecha, abajo e izquierda.
        assert_eq!(sector_from_theta(0.0, 4), 0);
        assert_eq!(sector_from_theta(std::f32::consts::FRAC_PI_2, 4), 1);
        assert_eq!(sector_from_theta(std::f32::consts::PI, 4), 2);
        assert_eq!(sector_from_theta(-std::f32::consts::FRAC_PI_2, 4), 3);
    }

    #[test]
    fn projection_2_5d_is_mirrored_and_safe() {
        let tilt = Vec2::new(0.6, -0.8);
        for p in [Vec2::new(0.0, 0.5), Vec2::new(0.3, -0.2), Vec2::new(-0.7, 0.4), Vec2::new(0.9, 0.9)] {
            let q = project_25d(p, tilt, SAG_STRENGTH);
            // Simetría central: con la inclinación opuesta, el punto opuesto
            // se proyecta al opuesto exacto.
            let opposite = project_25d(-p, -tilt, SAG_STRENGTH);
            assert!((opposite + q).length() < 1e-6, "{p:?}: {opposite:?} vs {q:?}");
            // Acotado y finito.
            assert!(q.is_finite() && q.length() <= p.length() * 2.0 + 0.2, "{p:?} -> {q:?}");
            // El ida y vuelta con `project_25d(..., -tilt)` devuelve el original.
            let back = project_25d(q, -tilt, SAG_STRENGTH);
            assert!((back - p).length() < 1e-4, "{p:?} -> {q:?} -> {back:?}");
            // reduced_motion desactiva el hundimiento por completo.
            assert_eq!(project_25d(p, tilt, sag_strength(true)), p);
        }
        // El lado apuntado se encoge y el opuesto crece.
        let p = Vec2::new(0.8, 0.0);
        let t = Vec2::new(1.0, 0.0);
        assert!(project_25d(p, t, SAG_STRENGTH).length() < p.length());
        assert!(project_25d(-p, t, SAG_STRENGTH).length() > p.length());
    }

    #[test]
    fn tilt_target_prefers_cursor_and_falls_back_to_sector_center() {
        let cursor = Some(Vec2::new(2.0, 0.0));
        assert_eq!(tilt_target(cursor, 0, 8), Vec2::new(1.0, 0.0));
        let sector = tilt_target(None, 2, 8);
        assert!((sector - Vec2::new(1.0, 0.0)).length() < 1e-5);
        let top = tilt_target(Some(Vec2::ZERO), 0, 8);
        assert!((top - Vec2::new(0.0, -1.0)).length() < 1e-5);
    }

    #[test]
    fn archetypes_are_data_driven_and_have_eight_entries() {
        assert_eq!(ARCHETYPES.len(), 8);
        assert_eq!(weapon_of(&ARCHETYPES[0], 0), Some(WeaponKind::Pistol));
        assert_eq!(weapon_of(&ARCHETYPES[1], 0), Some(WeaponKind::Rifle));
        assert_eq!(weapon_of(&ARCHETYPES[2], 0), Some(WeaponKind::Sniper));
        assert_eq!(weapon_of(&ARCHETYPES[3], 0), Some(WeaponKind::Launcher));
        for i in 4..7 {
            assert_eq!(ARCHETYPES[i].content, SlotContent::Vacant);
        }
        assert_eq!(ARCHETYPES[7].content, SlotContent::EmptyHands);
        assert_eq!(bullet_row(1, 3), "• • •");
        assert_eq!(bullet_row(0, 1), "");
    }

    #[test]
    fn cross_slots_use_shared_projection() {
        let t = Vec2::new(-1.0, 0.0);
        let left = cross_slot_position(0, 500.0, 1.0, t, SAG_STRENGTH, 0.0);
        let right = cross_slot_position(4, 500.0, 1.0, t, SAG_STRENGTH, 0.0);
        // El de la izquierda (lado apuntado) queda más cerca del centro que el de la derecha.
        assert!(left.length() < right.length());
        // reduced_motion lo deja sin deformar.
        let flat = cross_slot_position(0, 500.0, 1.0, t, sag_strength(true), 0.0);
        assert!((flat - dock_slot_norm(0, 0.0) * 500.0).length() < 1e-4);
    }

    fn wheel_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<crate::menu::Menu>()
            .init_resource::<crate::player::Driving>()
            .init_resource::<crate::hud::Paused>()
            .insert_resource(Ammo::starting())
            .insert_resource(Attachments::default())
            .insert_resource(GripState::test_with_aim(0.0))
            .init_resource::<WheelState>()
            .add_message::<MouseWheel>()
            .add_message::<CursorMoved>()
            .add_message::<SelectWeapon>()
            .add_message::<Notice>()
            .add_systems(Update, toggle_wheel)
            .add_systems(Update, spin_wheel.after(toggle_wheel))
            .add_systems(Update, clear_buttons.after(spin_wheel));
        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Pistol;
        app.world_mut().spawn((WheelRoot, Visibility::Hidden));
        app.world_mut().spawn((
            PrimaryWindow,
            Window { resolution: WindowResolution::new(1600, 900), ..default() },
            CursorOptions::default(),
        ));
        app
    }

    fn clear_buttons(mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>) {
        keys.clear();
        mouse.clear();
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
    }

    fn release(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
        app.update();
    }

    fn move_cursor(app: &mut App, window: Entity, pos: Vec2) {
        app.world_mut()
            .resource_mut::<bevy::ecs::message::Messages<CursorMoved>>()
            .write(CursorMoved { window, position: pos, delta: None });
        app.update();
    }

    fn drain_picks(app: &mut App) -> Vec<Option<WeaponKind>> {
        app.world_mut()
            .resource_mut::<bevy::ecs::message::Messages<SelectWeapon>>()
            .drain()
            .map(|m| m.0)
            .collect()
    }

    fn drain_notices(app: &mut App) -> Vec<String> {
        app.world_mut()
            .resource_mut::<bevy::ecs::message::Messages<Notice>>()
            .drain()
            .map(|m| m.0)
            .collect()
    }

    fn primary_window(app: &mut App) -> Entity {
        app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(app.world()).unwrap()
    }

    #[test]
    fn tab_opens_frees_cursor_and_cursor_picks_sectors() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        assert!(app.world().resource::<WheelState>().open);
        let mut cursor = app.world_mut().query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        let opts = cursor.single(app.world()).unwrap();
        assert_eq!(opts.grab_mode, CursorGrabMode::None);
        assert!(opts.visible);
        release(&mut app, KeyCode::Tab);
        assert!(app.world().resource::<WheelState>().open, "toque corto = modo toggle");

        // Centro en (800, 450). Arriba = 0 (Pistolas), derecha = 2 (Precisión),
        // abajo = 4 (Escopetas), izquierda = 6 (Especial).
        move_cursor(&mut app, window, Vec2::new(800.0, 150.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 0);
        move_cursor(&mut app, window, Vec2::new(1150.0, 450.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 2);
        move_cursor(&mut app, window, Vec2::new(800.0, 750.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 4);
        move_cursor(&mut app, window, Vec2::new(450.0, 450.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 6);
        move_cursor(&mut app, window, Vec2::new(800.0, 150.0));
        press(&mut app, KeyCode::Tab);
        assert!(!app.world().resource::<WheelState>().open);
        assert_eq!(drain_picks(&mut app), vec![Some(WeaponKind::Pistol)]);
    }

    #[test]
    fn holding_tab_and_releasing_equips_immediately() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        // Mantener Tab más de FLICK_HOLD_S mientras se mueve el cursor.
        for _ in 0..20 {
            app.update();
        }
        move_cursor(&mut app, window, Vec2::new(1150.0, 450.0));
        app.world_mut().resource_mut::<Ammo>().owned[WeaponKind::Sniper.index()] = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Tab);
        app.update();
        assert!(!app.world().resource::<WheelState>().open, "soltar tras mantener equipa");
        assert_eq!(drain_picks(&mut app), vec![Some(WeaponKind::Sniper)]);
    }

    #[test]
    fn locked_and_vacant_sectors_behave_without_breaking() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        // Derecha: Precisión (francotirador bloqueado en Ammo::starting).
        move_cursor(&mut app, window, Vec2::new(1150.0, 450.0));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<WheelState>().open, "bloqueada sigue abierta");
        let notices = drain_notices(&mut app);
        assert!(notices.iter().any(|n| n.to_lowercase().contains("francotirador")), "{notices:?}");
        assert!(app.world().resource::<WheelState>().error.value > 0.0);
        assert!(drain_picks(&mut app).is_empty());
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);

        // Abajo: Escopetas (vacío reservado): sin aviso ni sacudida.
        let before = app.world().resource::<WheelState>().error.value;
        move_cursor(&mut app, window, Vec2::new(800.0, 750.0));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<WheelState>().open);
        assert!(drain_notices(&mut app).is_empty());
        assert!(drain_picks(&mut app).is_empty());
        assert!(app.world().resource::<WheelState>().error.value <= before + 1e-4);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);

        // Arriba-izquierda (sector 7): manos vacías.
        move_cursor(&mut app, window, Vec2::new(500.0, 150.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 7);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<WheelState>().open);
        assert_eq!(drain_picks(&mut app), vec![None]);
    }

    #[test]
    fn ui_update_runs_with_springs_material_and_reduced_motion() {
        use crate::settings::Settings;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
            .insert_resource(Ammo::starting())
            .insert_resource(Attachments::default())
            .insert_resource(Settings::default())
            .insert_resource(WheelState { open: true, ..default() })
            .init_resource::<Assets<WeaponWheelMaterial>>()
            .add_systems(Update, update_wheel_ui);
        app.world_mut().spawn((PrimaryWindow, Window { resolution: WindowResolution::new(1600, 900), ..default() }));

        let ui_entity = |world: &mut World| {
            world
                .spawn((
                    Node::default(),
                    UiTransform::IDENTITY,
                    Text::new(""),
                    TextFont { font_size: bevy::text::FontSize::Px(10.0), ..default() },
                    TextColor(Color::WHITE),
                    BackgroundColor(PANEL),
                    Visibility::Hidden,
                ))
                .id()
        };
        let mut ids = Vec::new();
        for _ in 0..12 {
            ids.push(ui_entity(app.world_mut()));
        }
        let material = app.world_mut().resource_mut::<Assets<WeaponWheelMaterial>>().add(WeaponWheelMaterial {
            anim: Vec4::ZERO,
            layout: Vec4::ZERO,
            hot_a: Vec4::ZERO,
            hot_b: Vec4::ZERO,
            hot_c: Vec4::ZERO,
            hot_d: Vec4::ZERO,
            cursor: Vec4::ZERO,
            tilt: Vec4::ZERO,
        });
        let root = app.world_mut().spawn((WheelRoot, Visibility::Hidden)).id();
        app.world_mut().resource_mut::<WheelState>().root = Some(root);
        app.world_mut().insert_resource(WheelUi {
            material: material.clone(),
            hub: ids[0],
            bull: ids[0],
            kicker: ids[0],
            name: ids[0],
            mag: ids[0],
            reserve: ids[0],
            status: ids[0],
            icons: std::array::from_fn(|_| Handle::default()),
            labels: (0..MAX_SLOTS)
                .map(|i| LabelEntities {
                    group: ids[1 + i % 2],
                    name: ids[3],
                    weapon: ids[4],
                    ammo: ids[5],
                    status: ids[6],
                    icon_prev: ids[7],
                    icon_curr: ids[8],
                    icon_next: ids[9],
                })
                .collect(),
            slots: (0..AttachmentSlot::ALL.len())
                .map(|_| CrossSlotEntities { group: ids[5], title: ids[6], sub: ids[7], lines: vec![ids[8]; 4] })
                .collect(),
            bars: (0..4).map(|_| BarEntities { fill: ids[9], value: ids[10], delta: ids[11] }).collect(),
            reveal: BakedCurve::preset(FeelCurveKind::OvershootSnap, 0.0, 0.0),
        });
        for _ in 0..20 {
            app.update();
        }
        assert!(app.world().resource::<WheelState>().open_spring.value > 0.5);
        assert_eq!(
            app.world().get::<Visibility>(ids[0]),
            Some(&Visibility::Inherited),
            "el toro del hub se revela con la rueda abierta"
        );
        let mat = app.world().resource::<Assets<WeaponWheelMaterial>>().get(&material).expect("material");
        assert!(mat.anim.x > 0.5, "abre hacia 1");
        assert_eq!(mat.layout.x, 8.0, "8 arquetipos dinámicos");
        assert_ne!(mat.layout.y, 0.0, "máscara de huecos vacíos");
        // Con reduced_motion el hundimiento queda a cero.
        app.world_mut().resource_mut::<Settings>().reduced_motion = true;
        for _ in 0..30 {
            app.update();
        }
        let mat = app.world().resource::<Assets<WeaponWheelMaterial>>().get(&material).expect("material");
        assert_eq!(mat.tilt.z, 0.0);
    }

    #[test]
    fn left_click_in_empty_hub_does_not_confirm_or_close() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        let center = Vec2::new(800.0, 450.0);
        assert!(in_hub(center, center, 450.0));
        app.world_mut()
            .resource_mut::<bevy::ecs::message::Messages<CursorMoved>>()
            .write(CursorMoved { window, position: center, delta: None });
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<WheelState>().open, "la rueda sigue abierta");
        assert_eq!(app.world().resource::<WheelState>().hovered_slot, None);
        assert!(drain_picks(&mut app).is_empty(), "no equipa arma");
    }

    #[test]
    fn left_click_on_attachment_card_in_hub_cycles_attachment_without_closing() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        let half = 450.0;
        let center = Vec2::new(800.0, 450.0);
        let mag_pos = center + cross_slot_position(3, half, 1.0, Vec2::ZERO, SAG_STRENGTH, 0.0);
        assert!(in_hub(mag_pos, center, half));
        move_cursor(&mut app, window, mag_pos);
        assert_eq!(app.world().resource::<WheelState>().hovered_slot, Some(3));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<WheelState>().open, "la rueda sigue abierta");
        assert!(drain_picks(&mut app).is_empty(), "no equipa arma");
        assert_eq!(
            app.world().resource::<Attachments>().0.get(WeaponKind::Pistol, AttachmentSlot::Mag),
            AttachmentId::MagExtended
        );
    }

    #[test]
    fn left_click_outside_hub_confirms_and_closes() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        let center = Vec2::new(800.0, 450.0);
        let outside = Vec2::new(800.0, 150.0);
        assert!(!in_hub(outside, center, 450.0));
        move_cursor(&mut app, window, outside);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<WheelState>().open, "clic fuera confirma y cierra");
        assert_eq!(drain_picks(&mut app), vec![Some(WeaponKind::Pistol)]);
    }

    #[test]
    fn tab_confirms_even_with_cursor_in_hub() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        let center = Vec2::new(800.0, 450.0);
        move_cursor(&mut app, window, center);
        assert_eq!(app.world().resource::<WheelState>().hovered_slot, None);
        press(&mut app, KeyCode::Tab);
        assert!(!app.world().resource::<WheelState>().open);
        assert_eq!(drain_picks(&mut app), vec![Some(WeaponKind::Pistol)]);
    }

    #[test]
    fn right_click_cycles_attachment_and_hot_swaps_magazine_rounds() {
        let mut app = wheel_app();
        let window = primary_window(&mut app);
        press(&mut app, KeyCode::Tab);
        release(&mut app, KeyCode::Tab);
        // Pistola arriba y cursor sobre la ranura de Cargador (índice 3) dentro del centro.
        move_cursor(&mut app, window, Vec2::new(800.0, 100.0));
        assert_eq!(app.world().resource::<WheelState>().slot, 0);
        let half = 450.0;
        let center = Vec2::new(800.0, 450.0);
        let mag_pos = center + cross_slot_position(3, half, 1.0, Vec2::ZERO, SAG_STRENGTH, 0.0);
        move_cursor(&mut app, window, mag_pos);
        assert_eq!(app.world().resource::<WheelState>().hovered_slot, Some(3));
        assert_eq!(app.world().resource::<WheelState>().slot, 0, "dentro del centro no cambia arquetipo");

        let start_mag = app.world().resource::<Ammo>().mag[WeaponKind::Pistol.index()];
        let start_reserve = app.world().resource::<Ammo>().reserve[WeaponKind::Pistol.index()];
        assert_eq!(start_mag, 12);

        // Clic derecho 1: estándar (12) -> ampliado (18): caben las mismas.
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Right);
        let att = app.world().resource::<Attachments>();
        assert_eq!(att.0.get(WeaponKind::Pistol, AttachmentSlot::Mag), AttachmentId::MagExtended);
        assert_eq!(app.world().resource::<Ammo>().mag[WeaponKind::Pistol.index()], start_mag);

        // Clic derecho 2: ampliado (18) -> rápido (9): sobran 3, vuelven a la reserva.
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Right);
        let att = app.world().resource::<Attachments>();
        assert_eq!(att.0.get(WeaponKind::Pistol, AttachmentSlot::Mag), AttachmentId::MagFast);
        let ammo = app.world().resource::<Ammo>();
        assert_eq!(ammo.mag[WeaponKind::Pistol.index()], 9);
        assert_eq!(ammo.reserve[WeaponKind::Pistol.index()], start_reserve + 3);
        assert_eq!(
            ammo.mag[WeaponKind::Pistol.index()] + ammo.reserve[WeaponKind::Pistol.index()],
            start_mag + start_reserve,
            "ni se pierden ni se duplican balas"
        );
    }

    #[test]
    fn bull_emblem_is_top_center_inside_hub_and_clear_of_dock() {
        let hub_half = 30.0; // el hub mide 60 vmin de diámetro
        let bottom = BULL_TOP_VMIN + BULL_BADGE_H_VMIN;
        assert!(BULL_TOP_VMIN > 0.0);
        assert!(bottom < hub_half, "el emblema cabe en la mitad superior del hub");
        let half_w = BULL_BADGE_W_VMIN * 0.5;
        let top_y = BULL_TOP_VMIN - hub_half;
        let corner_r = (half_w * half_w + top_y * top_y).sqrt();
        assert!(corner_r < hub_half, "las esquinas {corner_r:.2} no salen del círculo {hub_half}");
        // La fila de accesorios arranca en DOCK_Y (0.30 normalizado = 15 vmin bajo el centro).
        let dock_top_from_hub_top = hub_half + dock_slot_norm(0, 0.0).y * 50.0 - DOCK_H_VMIN * 0.5;
        assert!(bottom < dock_top_from_hub_top, "el toro no tapa la fila de accesorios");
        // Aspecto del recuadro coherente con la imagen (800x783).
        let ratio = BULL_W_VMIN / BULL_H_VMIN;
        assert!((ratio - 1.022).abs() < 0.01, "aspecto del toro {ratio}");
    }

    #[test]
    fn bull_asset_is_black_rgba_png_with_matching_aspect() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(BULL_ASSET_PATH);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("falta {}: {e}", path.display()));
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG válido");
        assert_eq!(bytes[25], 6, "RGBA con alfa");
        let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as f32;
        let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as f32;
        let aspect = w / h;
        assert!((aspect - BULL_W_VMIN / BULL_H_VMIN).abs() < 0.01, "PNG {w}x{h} no cuadra con el nodo");
    }

    #[test]
    fn palette_is_yellow_gold_on_dark() {
        let y = YELLOW.to_srgba();
        assert!(y.red > 0.95 && y.green > 0.75 && y.blue < 0.35, "amarillo vivo #FFD23F");
        for (name, c) in [
            ("YELLOW", YELLOW),
            ("PALE", PALE),
            ("SOFT", SOFT),
            ("PLUS", PLUS),
            ("MINUS", MINUS),
            ("HAIRLINE", HAIRLINE),
        ] {
            let c = c.to_srgba();
            assert!(c.red >= c.green && c.green > c.blue, "{name} debe estar en gama amarilla/dorada");
        }
        let p = PANEL.to_srgba();
        assert!(p.red < 0.1 && p.green < 0.1 && p.blue < 0.1 && p.alpha > 0.5, "fondo oscuro legible");
        let wesl = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui/weapon_wheel.wesl"),
        )
        .unwrap();
        assert!(wesl.contains("1.0, 0.824, 0.247"), "el shader usa el amarillo de la rueda");
        assert!(!wesl.contains("0.55, 0.90, 1.00"), "sin restos del cian anterior");
    }
}
