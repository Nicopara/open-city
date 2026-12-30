//! Desenfoque visible del personaje al apuntar (ADS, estilo Arc Raiders).
//!
//! - Una cámara `AdsMaskCamera` (capa 1, orden -1, sin efectos) pinta la
//!   silueta del jugador sobre una imagen RGBA8 a media resolución que se copia
//!   cada fotograma de la cámara principal.
//! - La cámara principal ve las capas 0 y 1; solo las mallas colgadas de la
//!   raíz visual del jugador están en la capa 1 (y sus materiales pasan a
//!   render forward para que la cámara de máscara los dibuje aunque el juego
//!   use el paso diferido).
//! - `step_ads_blur` decide la fuerza con `GripState::aim_weight()` (muelle ya
//!   suavizado), cuelga `CharacterBlur` de la `MainCamera` mientras la fuerza
//!   sea notable y activa la cámara de máscara solo entonces (coste cero en
//!   cadera). Se anula con la mira del francotirador, con `ScopeView` activo,
//!   conduciendo o fuera de la tercera persona.

use bevy::asset::AssetId;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::material::OpaqueRendererMethod;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::DebandDither;
use bevy::window::PrimaryWindow;
use city_render::character_blur::{CharacterBlur, CharacterBlurMask};

use crate::player::{CameraMode, Driving, MainCamera, PlayerVisualRoot};
use crate::scope::ScopeView;
use crate::settings::{Quality, Settings};
use crate::weapon::{Aiming, GripState, WeaponKind};

/// Capa de render del personaje del jugador: la cámara de máscara solo ve esta.
pub const PLAYER_MASK_LAYER: usize = 1;
/// Radio del desenfoque a ADS completo (píxeles a 1080p), por calidad.
pub const ADS_BLUR_RADIUS_LOW_PX: f32 = 10.0;
pub const ADS_BLUR_RADIUS_MEDIUM_PX: f32 = 12.0;
pub const ADS_BLUR_RADIUS_HIGH_PX: f32 = 14.0;
/// Por debajo de esta fuerza no se cuelga `CharacterBlur` ni se activa la máscara.
pub const ADS_BLUR_MIN_STRENGTH: f32 = 0.01;

/// Radio en px y marcas de calidad (`lite`, `alta`) para el shader.
pub fn quality_params(quality: Quality) -> (f32, f32, f32) {
    match quality {
        Quality::Low => (ADS_BLUR_RADIUS_LOW_PX, 1.0, 0.0),
        Quality::Medium => (ADS_BLUR_RADIUS_MEDIUM_PX, 0.0, 0.0),
        Quality::High => (ADS_BLUR_RADIUS_HIGH_PX, 0.0, 1.0),
    }
}

/// Fuerza 0..1 del desenfoque: peso suavizado del apuntado, anulado al apuntar
/// con la mira del francotirador, con el visor abierto, conduciendo o fuera de
/// la tercera persona.
pub fn blur_strength(
    aim_weight: f32,
    kind: WeaponKind,
    _aiming: bool,
    scoped: bool,
    driving: bool,
    third_person: bool,
) -> f32 {
    // El francotirador usa el visor (nunca blur de personaje, tampoco al soltar):
    // evita que CharacterBlur y RifleScope coincidan en los fotogramas de transición.
    if !third_person || driving || scoped || kind == WeaponKind::Sniper {
        return 0.0;
    }
    aim_weight.clamp(0.0, 1.0)
}

/// Cámara que pinta la máscara de silueta del jugador.
#[derive(Component)]
pub struct AdsMaskCamera;

/// Imagen y tamaño actuales de la máscara (se rehace en resize).
#[derive(Resource, Default)]
pub struct AdsMaskState {
    handle: Option<Handle<Image>>,
    size: UVec2,
}

fn mask_image(size: UVec2) -> Image {
    Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    )
}

/// Decide el desenfoque, cuelga/quita `CharacterBlur` de la `MainCamera`, crea o
/// redimensiona la máscara y copia pose/lente de la cámara a la de máscara.
pub fn step_ads_blur(
    mut commands: Commands,
    mut state: ResMut<AdsMaskState>,
    mut mask_resource: ResMut<CharacterBlurMask>,
    mut images: Option<ResMut<Assets<Image>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    grip: Option<Res<GripState>>,
    aiming: Option<Res<Aiming>>,
    scope: Option<Res<ScopeView>>,
    driving: Option<Res<Driving>>,
    mode: Option<Res<CameraMode>>,
    settings: Option<Res<Settings>>,
    mut cam: Query<(Entity, &Transform, &Projection, Option<&mut CharacterBlur>), With<MainCamera>>,
    mut mask_cams: Query<(&mut Transform, &mut Projection, &mut Camera), (With<AdsMaskCamera>, Without<MainCamera>)>,
) {
    let Ok((cam_entity, cam_tf, cam_proj, existing)) = cam.single_mut() else { return };
    let third_person = mode.as_ref().is_none_or(|m| **m == CameraMode::ThirdPerson);
    let scoped = scope.is_some_and(|s| s.active || s.frame.active || s.frame.hide_body);
    let aim_weight = grip.as_ref().map_or(0.0, |g| g.aim_weight());
    let kind = grip.as_ref().map_or(WeaponKind::Pistol, |g| g.kind);
    let aiming_now = aiming.is_some_and(|a| a.0);
    let driving_now = driving.is_some_and(|d| d.0.is_some());
    let strength = blur_strength(aim_weight, kind, aiming_now, scoped, driving_now, third_person);

    if strength <= ADS_BLUR_MIN_STRENGTH {
        if existing.is_some() {
            commands.entity(cam_entity).remove::<CharacterBlur>();
        }
        for (_, _, mut camera) in &mut mask_cams {
            camera.is_active = false;
        }
        return;
    }

    let window = windows.single().ok();
    let (width_px, height_px) = window.map_or((1920, 1080), |w| (w.physical_width().max(2), w.physical_height().max(2)));
    let aspect = width_px as f32 / height_px as f32;
    let quality = settings.as_ref().map_or(Quality::High, |s| s.quality);
    let (radius_px, lite, high) = quality_params(quality);
    let blur = CharacterBlur {
        params: Vec4::new(strength, radius_px, aspect, height_px as f32),
        flags: Vec4::new(lite, high, 0.0, 0.0),
    };
    match existing {
        Some(mut current) => {
            if *current != blur {
                *current = blur;
            }
        }
        None => {
            commands.entity(cam_entity).insert(blur);
        }
    }

    // Sin ventana (pruebas sin gráfica) no hay imagen de máscara que gestionar.
    let Some(window) = window else { return };
    let Some(images) = images.as_deref_mut() else { return };
    let physical = UVec2::new(window.physical_width().max(2), window.physical_height().max(2));
    let half = UVec2::new((physical.x / 2).max(1), (physical.y / 2).max(1));

    if state.handle.is_none() {
        let handle = images.add(mask_image(half));
        state.handle = Some(handle.clone());
        state.size = half;
        mask_resource.0 = Some(handle);
    } else if state.size != half {
        let handle = state.handle.as_ref().expect("máscara creada").clone();
        let _ = images.insert(handle.id(), mask_image(half));
        state.size = half;
    }

    let handle = state.handle.as_ref().expect("máscara creada").clone();
    if mask_cams.is_empty() {
        commands.spawn((
            Name::new("cámara máscara del personaje"),
            AdsMaskCamera,
            Camera3d::default(),
            Camera {
                // Antes que la principal: la máscara de este fotograma ya está lista al dibujarla.
                order: -1,
                is_active: true,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            Tonemapping::None,
            DebandDither::Disabled,
            RenderTarget::Image(handle.into()),
            RenderLayers::layer(PLAYER_MASK_LAYER),
            *cam_tf,
            cam_proj.clone(),
        ));
    } else {
        for (mut tf, mut proj, mut camera) in &mut mask_cams {
            camera.is_active = true;
            *tf = *cam_tf;
            *proj = cam_proj.clone();
        }
    }
}

/// Marca todas las mallas colgadas de la raíz visual del jugador con las capas
/// 0 y 1 (la principal ve ambas; la cámara de máscara solo la 1) y pasa sus
/// materiales a render forward para que la cámara de máscara los dibuje aunque
/// el juego use el paso diferido.
pub fn tag_player_meshes(
    mut commands: Commands,
    roots: Query<Entity, With<PlayerVisualRoot>>,
    children: Query<&Children>,
    meshes: Query<(Option<&RenderLayers>, Option<&MeshMaterial3d<StandardMaterial>>), With<Mesh3d>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut cloned: Local<std::collections::HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>>,
) {
    let layers = RenderLayers::from_layers(&[0, PLAYER_MASK_LAYER]);
    for root in &roots {
        for entity in children.iter_descendants(root) {
            let Ok((maybe_layers, material)) = meshes.get(entity) else { continue };
            if maybe_layers != Some(&layers) {
                commands.entity(entity).insert(layers.clone());
            }
            let (Some(mesh_mat), Some(materials)) = (material, materials.as_deref_mut()) else { continue };
            let needs_forward = materials
                .get(&mesh_mat.0)
                .is_some_and(|mat| mat.opaque_render_method != OpaqueRendererMethod::Forward);
            if !needs_forward {
                continue;
            }
            let handle = if let Some(handle) = cloned.get(&mesh_mat.0.id()) {
                handle.clone()
            } else {
                let Some(source) = materials.get(&mesh_mat.0).cloned() else { continue };
                let mut mat = source;
                mat.opaque_render_method = OpaqueRendererMethod::Forward;
                let handle = materials.add(mat);
                cloned.insert(mesh_mat.0.id(), handle.clone());
                handle
            };
            commands.entity(entity).insert(MeshMaterial3d(handle));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;

    fn blur_of(app: &mut App) -> Option<CharacterBlur> {
        let w = app.world_mut();
        w.query_filtered::<Option<&CharacterBlur>, With<MainCamera>>()
            .single(w)
            .ok()
            .flatten()
            .copied()
    }

    fn app_with_ads() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<AdsMaskState>()
            .init_resource::<CharacterBlurMask>()
            .init_resource::<Driving>()
            .init_resource::<CameraMode>()
            .init_resource::<Settings>()
            .insert_resource(Aiming(true))
            .insert_resource(GripState::test_with_aim(1.0))
            .add_systems(Update, step_ads_blur);
        app.world_mut().spawn((
            MainCamera { yaw: 0.0, pitch: 0.0 },
            Transform::default(),
            Projection::Perspective(PerspectiveProjection::default()),
        ));
        app
    }

    #[test]
    fn blur_strength_follows_aim_and_cancels_when_scoped_or_special() {
        let rifle = WeaponKind::Rifle;
        assert_eq!(blur_strength(0.0, rifle, false, false, false, true), 0.0);
        assert!((blur_strength(0.8, rifle, true, false, false, true) - 0.8).abs() < 1e-6);
        assert_eq!(blur_strength(1.0, rifle, true, true, false, true), 0.0, "el visor lo anula");
        assert_eq!(blur_strength(1.0, rifle, true, false, true, true), 0.0, "conduciendo no");
        assert_eq!(blur_strength(1.0, rifle, true, false, false, false), 0.0, "fuera de tercera persona no");
        assert_eq!(blur_strength(1.0, WeaponKind::Sniper, true, false, false, true), 0.0, "francotirador nunca desenfoca personaje");
        assert_eq!(blur_strength(0.5, WeaponKind::Sniper, false, false, false, true), 0.0, "tampoco al soltar el visor");
        // La intensidad se acota.
        assert_eq!(blur_strength(2.0, rifle, true, false, false, true), 1.0);
    }

    #[test]
    fn step_ads_blur_hangs_and_removes_the_effect_by_aim_weight_and_scope() {
        let mut app = app_with_ads();
        app.update();
        let blur = blur_of(&mut app).expect("apuntando hay CharacterBlur");
        assert!((blur.params.x - 1.0).abs() < 1e-5, "fuerza {}", blur.params.x);
        assert_eq!(blur.params.y, ADS_BLUR_RADIUS_HIGH_PX);
        assert_eq!(blur.flags, Vec4::new(0.0, 1.0, 0.0, 0.0), "calidad alta = 12 taps");
        // Calidad media y baja cambian radio y modo lite.
        app.world_mut().resource_mut::<Settings>().quality = Quality::Low;
        app.update();
        let blur = blur_of(&mut app).unwrap();
        assert_eq!(blur.params.y, ADS_BLUR_RADIUS_LOW_PX);
        assert_eq!(blur.flags, Vec4::new(1.0, 0.0, 0.0, 0.0));
        app.world_mut().resource_mut::<Settings>().quality = Quality::Medium;
        app.update();
        assert_eq!(blur_of(&mut app).unwrap().flags, Vec4::new(0.0, 0.0, 0.0, 0.0));

        // Con el visor activo se quita.
        let mut scope = ScopeView::default();
        scope.active = true;
        app.insert_resource(scope);
        app.update();
        assert!(blur_of(&mut app).is_none(), "el visor anula el desenfoque");
        app.insert_resource(ScopeView::default());
        app.update();
        assert!(blur_of(&mut app).is_some());

        // Conducir, cámara libre y francotirador apuntando también lo quitan.
        let car = app.world_mut().spawn_empty().id();
        app.insert_resource(Driving(Some(car)));
        app.update();
        assert!(blur_of(&mut app).is_none(), "conduciendo no");
        app.insert_resource(Driving(None));
        *app.world_mut().resource_mut::<CameraMode>() = CameraMode::Fly;
        app.update();
        assert!(blur_of(&mut app).is_none(), "cámara libre no");
        app.insert_resource(CameraMode::ThirdPerson);
        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Sniper;
        app.update();
        assert!(blur_of(&mut app).is_none(), "francotirador apuntando no");
        app.world_mut().resource_mut::<GripState>().kind = WeaponKind::Rifle;

        // Sin peso de apuntado (cadera) se quita del todo.
        app.insert_resource(GripState::test_with_aim(0.0));
        app.update();
        assert!(blur_of(&mut app).is_none(), "en cadera no hay desenfoque");
    }

    #[derive(Resource, Default)]
    struct BlurWatch {
        added: u32,
        present: u32,
        changed: u32,
        last: Option<CharacterBlur>,
    }

    fn watch_blur(
        mut w: ResMut<BlurWatch>,
        added: Query<(), Added<CharacterBlur>>,
        current: Query<&CharacterBlur, With<MainCamera>>,
    ) {
        if !added.is_empty() {
            w.added += 1;
        }
        if let Ok(c) = current.single() {
            w.present += 1;
            if w.last != Some(*c) {
                w.changed += 1;
            }
            w.last = Some(*c);
        } else {
            w.last = None;
        }
    }

    #[test]
    fn blur_mutates_in_place_while_aim_weight_changes() {
        let mut app = app_with_ads();
        app.init_resource::<BlurWatch>();
        app.add_systems(Last, watch_blur);
        app.update();
        assert!(blur_of(&mut app).is_some());
        let last = blur_of(&mut app);
        {
            let mut w = app.world_mut().resource_mut::<BlurWatch>();
            w.added = 0;
            w.present = 0;
            w.changed = 0;
            w.last = last;
        }
        for i in 1..=10 {
            let s = 1.0 - i as f32 * 0.05;
            app.insert_resource(GripState::test_with_aim(s));
            app.update();
            assert!(blur_of(&mut app).is_some(), "sigue colgado mientras cambia la fuerza");
        }
        let w = app.world().resource::<BlurWatch>();
        assert!(w.present >= 10, "presente todos los fotogramas: {}", w.present);
        assert_eq!(w.added, 0, "no se reinserta mientras cambia la fuerza");
        assert!(w.changed >= 8, "la fuerza se actualiza in situ: {}", w.changed);

        // Al quedarse en cadera se quita una sola vez.
        app.insert_resource(GripState::test_with_aim(0.0));
        app.update();
        assert!(blur_of(&mut app).is_none(), "en cadera se quita");
    }

    #[test]
    fn tag_player_meshes_adds_mask_layer_and_forward_material() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<StandardMaterial>()
            .add_systems(Update, tag_player_meshes);
        let mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                opaque_render_method: OpaqueRendererMethod::Deferred,
                ..default()
            });
        let root = app
            .world_mut()
            .spawn((PlayerVisualRoot::default(), Transform::default(), Visibility::default()))
            .id();
        let avatar = app
            .world_mut()
            .spawn((Mesh3d(Handle::default()), MeshMaterial3d(mat.clone()), Transform::default(), ChildOf(root)))
            .id();
        let other = app
            .world_mut()
            .spawn((Mesh3d(Handle::default()), MeshMaterial3d(mat.clone()), Transform::default()))
            .id();
        app.update();
        let layers = RenderLayers::from_layers(&[0, PLAYER_MASK_LAYER]);
        assert_eq!(app.world().get::<RenderLayers>(avatar).cloned(), Some(layers), "malla del jugador en capas 0 y 1");
        assert!((0..2).all(|layer| app.world().get::<RenderLayers>(avatar).unwrap().intersects(&RenderLayers::layer(layer))));
        assert!(app.world().get::<RenderLayers>(other).is_none(), "las mallas ajenas no se tocan");
        let mm = app.world().get::<MeshMaterial3d<StandardMaterial>>(avatar).unwrap();
        assert_eq!(
            app.world().resource::<Assets<StandardMaterial>>().get(&mm.0).unwrap().opaque_render_method,
            OpaqueRendererMethod::Forward,
            "material del jugador en forward para la cámara de máscara"
        );
        assert_eq!(
            app.world().resource::<Assets<StandardMaterial>>().get(&mat).unwrap().opaque_render_method,
            OpaqueRendererMethod::Deferred,
            "el material original no se modifica"
        );
    }
}
