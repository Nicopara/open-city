//! Controlador de personaje en tercera persona con `bevy-tnua` 0.33.2 sobre Avian3D (documento 02 §4).
//!
//! Este módulo solo traduce la intención de movimiento ([`MoveIntent`]) a Tnua. La lectura de
//! teclado/ratón y la cámara pertenecen a `city_app` (documento 02 §3).

use avian3d::prelude::*;
use bevy::prelude::*;
use bevy_tnua::builtins::{TnuaBuiltinJump, TnuaBuiltinJumpConfig, TnuaBuiltinWalk, TnuaBuiltinWalkConfig};
use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::prelude::*;

/// Capa de choque de setos y matas: los coches y las balas chocan con ellos, el personaje los
/// atraviesa.
pub const FOLIAGE: LayerMask = LayerMask(1 << 1);

/// Dimensiones del personaje (m). Provisionales (docs/DECISIONES_FASE1.md §4).
pub const CAPSULE_RADIUS_M: f32 = 0.3;
/// Longitud del tramo cilíndrico: altura total = 2·0,3 + 1,1 = 1,70 m.
pub const CAPSULE_SEGMENT_M: f32 = 1.1;
/// Altura del centro de la cápsula sobre el suelo. Margen bajo la cápsula: 1,0 − 0,85 = 0,15 m.
pub const FLOAT_HEIGHT_M: f32 = 1.0;
/// Velocidades (m/s). Provisionales.
pub const WALK_SPEED_MS: f32 = 1.5;
pub const RUN_SPEED_MS: f32 = 5.0;
pub const CROUCH_SPEED_MS: f32 = 1.2;
pub const JUMP_HEIGHT_M: f32 = 0.8;

#[derive(TnuaScheme)]
#[scheme(basis = TnuaBuiltinWalk)]
pub enum CharacterScheme {
    Jump(TnuaBuiltinJump),
}

pub type CharacterController = TnuaController<CharacterScheme>;

/// ¿Pisa suelo? En una escalera también, aunque suba deprisa.
pub fn on_ground(ctrl: &CharacterController) -> bool {
    ctrl.is_airborne().is_ok_and(|air| !air)
}

/// Intención de movimiento del personaje, escrita por la capa de entrada.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct MoveIntent {
    /// Dirección horizontal en coordenadas de mundo (se normaliza).
    pub direction: Vec3,
    pub run: bool,
    pub jump: bool,
    pub crouch: bool,
}

/// Pesos suavizados (0..1) de carrera y agachado que aplica la capa de juego.
/// Sin este componente se usan los booleanos de [`MoveIntent`].
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct MoveBlend {
    /// 0 = andar, 1 = correr a toda velocidad.
    pub run: f32,
    /// 0 = de pie, 1 = agachado.
    pub crouch: f32,
}

#[derive(Component, Debug, Default)]
pub struct PlayerCharacter;

/// Registra Tnua y su integración con Avian. Requiere `PhysicsPlugins`.
pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TnuaControllerPlugin::<CharacterScheme>::new(FixedUpdate),
            TnuaAvian3dPlugin::new(FixedUpdate),
        ))
        .add_systems(FixedUpdate, feed_character.in_set(TnuaUserControlsSystems));
    }
}

/// Crea el personaje con los pies en `feet`.
pub fn spawn_player(commands: &mut Commands, configs: &mut Assets<CharacterSchemeConfig>, feet: Vec3) -> Entity {
    let config = configs.add(CharacterSchemeConfig {
        basis: TnuaBuiltinWalkConfig { speed: RUN_SPEED_MS, float_height: FLOAT_HEIGHT_M, ..default() },
        jump: TnuaBuiltinJumpConfig { height: JUMP_HEIGHT_M, ..default() },
    });
    commands
        .spawn((
            Name::new("player"),
            PlayerCharacter,
            MoveIntent::default(),
            Transform::from_translation(feet + Vec3::Y * FLOAT_HEIGHT_M),
            Visibility::default(),
            RigidBody::Dynamic,
            Collider::capsule(CAPSULE_RADIUS_M, CAPSULE_SEGMENT_M),
            TnuaController::<CharacterScheme>::default(),
            TnuaConfig::<CharacterScheme>(config),
            TnuaAvian3dSensorShape(Collider::cylinder(CAPSULE_RADIUS_M - 0.01, 0.0)),
            CollisionLayers::new(LayerMask::DEFAULT, !FOLIAGE),
            LockedAxes::new().lock_rotation_x().lock_rotation_z(),
        ))
        .id()
}

/// Fracción de `RUN_SPEED_MS` a la que se mueve el personaje: agachado no corre.
fn speed_scale(intent: &MoveIntent) -> f32 {
    if intent.crouch {
        CROUCH_SPEED_MS / RUN_SPEED_MS
    } else if intent.run {
        1.0
    } else {
        WALK_SPEED_MS / RUN_SPEED_MS
    }
}

fn smoothstep01(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Escala de velocidad mezclada con pesos suavizados 0..1:
/// `lerp(andar, correr, smoothstep(run))` y después `lerp(escala, agachado, smoothstep(crouch))`.
/// Si los pesos no son finitos cae a la escala booleana de [`speed_scale`].
pub fn speed_scale_blended(intent: &MoveIntent, blend: &MoveBlend) -> f32 {
    if !blend.run.is_finite() || !blend.crouch.is_finite() {
        return speed_scale(intent);
    }
    let walk = WALK_SPEED_MS / RUN_SPEED_MS;
    let crouch = CROUCH_SPEED_MS / RUN_SPEED_MS;
    let scale = walk + (1.0 - walk) * smoothstep01(blend.run);
    scale + (crouch - scale) * smoothstep01(blend.crouch)
}

/// `desired_motion` en Tnua 0.33 es una fracción de `speed` (= velocidad de carrera).
fn feed_character(mut q: Query<(&MoveIntent, Option<&MoveBlend>, &mut TnuaController<CharacterScheme>)>) {
    for (intent, blend, mut ctrl) in &mut q {
        ctrl.initiate_action_feeding();
        let dir = Vec3::new(intent.direction.x, 0.0, intent.direction.z).normalize_or_zero();
        let scale = blend.map_or_else(|| speed_scale(intent), |blend| speed_scale_blended(intent, blend));
        ctrl.basis = TnuaBuiltinWalk { desired_motion: dir * scale, desired_forward: Dir3::new(dir).ok() };
        if intent.jump && !intent.crouch {
            ctrl.action(CharacterScheme::Jump(default()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crouch_scales_to_crouch_speed_and_ignores_run() {
        let walk = MoveIntent { direction: Vec3::X, ..default() };
        let run = MoveIntent { run: true, ..walk };
        let crouch = MoveIntent { run: true, crouch: true, ..walk };
        assert!((speed_scale(&walk) - WALK_SPEED_MS / RUN_SPEED_MS).abs() < 1e-6);
        assert!((speed_scale(&run) - 1.0).abs() < 1e-6);
        assert!((speed_scale(&crouch) - CROUCH_SPEED_MS / RUN_SPEED_MS).abs() < 1e-6);
        assert!(!MoveIntent::default().crouch);
    }

    #[test]
    fn feed_character_applies_crouch_scale() {
        let mut app = App::new();
        app.add_systems(Update, feed_character);
        let e = app
            .world_mut()
            .spawn((
                MoveIntent { direction: Vec3::X, run: true, jump: false, crouch: true },
                TnuaController::<CharacterScheme>::default(),
            ))
            .id();
        app.update();
        let ctrl = app.world().get::<TnuaController<CharacterScheme>>(e).unwrap();
        let speed = ctrl.basis.desired_motion.length();
        assert!((speed - CROUCH_SPEED_MS / RUN_SPEED_MS).abs() < 1e-5, "escala agachado: {speed}");
        assert!(ctrl.basis.desired_motion.x > 0.0);
    }

    #[test]
    fn blended_scale_mixes_walk_run_and_crouch_continuously() {
        let walk = WALK_SPEED_MS / RUN_SPEED_MS;
        let crouch = CROUCH_SPEED_MS / RUN_SPEED_MS;
        let intent = MoveIntent { direction: Vec3::X, run: true, ..default() };
        let at = |run: f32, crouch_w: f32| speed_scale_blended(&intent, &MoveBlend { run, crouch: crouch_w });
        assert!((at(0.0, 0.0) - walk).abs() < 1e-6);
        assert!((at(1.0, 0.0) - 1.0).abs() < 1e-6);
        assert!((at(0.5, 0.0) - (walk + 1.0) * 0.5).abs() < 1e-6, "smoothstep(0.5) = 0.5");
        assert!((at(1.0, 1.0) - crouch).abs() < 1e-6);
        assert!((at(1.0, 0.5) - (1.0 + crouch) * 0.5).abs() < 1e-6);
        let mut prev = at(0.0, 0.0);
        for i in 1..=50 {
            let s = at(i as f32 / 50.0, 0.0);
            assert!(s >= prev - 1e-6 && s <= 1.0, "monótona y acotada: {prev} -> {s}");
            prev = s;
        }
        // Pesos fuera de rango o no finitos: se acotan / vuelven a la escala booleana.
        assert!((at(2.0, 0.0) - 1.0).abs() < 1e-6);
        assert!((speed_scale_blended(&intent, &MoveBlend { run: f32::NAN, crouch: 0.0 }) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn feed_character_uses_blended_scale_when_present() {
        let mut app = App::new();
        app.add_systems(Update, feed_character);
        let e = app
            .world_mut()
            .spawn((
                MoveIntent { direction: Vec3::X, run: true, jump: false, crouch: false },
                MoveBlend { run: 0.5, crouch: 0.0 },
                TnuaController::<CharacterScheme>::default(),
            ))
            .id();
        app.update();
        let ctrl = app.world().get::<TnuaController<CharacterScheme>>(e).unwrap();
        let walk = WALK_SPEED_MS / RUN_SPEED_MS;
        let expected = (walk + 1.0) * 0.5;
        assert!((ctrl.basis.desired_motion.length() - expected).abs() < 1e-5);
    }
}
