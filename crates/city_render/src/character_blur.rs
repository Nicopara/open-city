//! Desenfoque del personaje al apuntar (ADS): pase de post-proceso con máscara de
//! silueta (`character_blur.wesl`). La cámara principal lleva [`CharacterBlur`]
//! solo mientras el efecto está activo; la máscara llega en la imagen de
//! [`CharacterBlurMask`] que pinta la cámara de máscara de `gameplay::ads_blur`.
//! Corre después de [`super::feel_postfx::FeelPostFx`] y antes de `tonemapping`.

use bevy::core_pipeline::{
    Core3d, Core3dSystems,
    FullscreenShader,
    fullscreen_material::fullscreen_material_system,
    tonemapping::tonemapping,
};
use bevy::ecs::error::BevyError;
use bevy::prelude::*;
use bevy::render::{
    Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
    camera::ExtractedCamera,
    extract_component::{
        ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
        UniformComponentPlugin,
    },
    render_asset::RenderAssets,
    render_resource::{
        BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
        CachedRenderPipelineId, Canonical, ColorTargetState, ColorWrites, FragmentState,
        Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline,
        RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
        ShaderType, Specializer, SpecializerKey, TextureFormat, TextureSampleType, TextureView,
        TextureViewId, Variants, binding_types::{sampler, texture_2d, uniform_buffer},
    },
    renderer::{RenderContext, RenderDevice, ViewQuery},
    texture::GpuImage,
    view::{ExtractedView, ViewTarget},
};

/// Uniformes del desenfoque del personaje, empaquetados para el shader:
/// - `params = (strength 0..1, radius_px a 1080p, aspect, alto de ventana en px)`
/// - `flags = (lite 0/1, calidad alta 0/1, _, _)`
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default, PartialEq)]
#[extract_app(RenderApp)]
pub struct CharacterBlur {
    pub params: Vec4,
    pub flags: Vec4,
}

/// Imagen a media resolución donde se pinta la silueta del personaje (alfa).
/// La rellena `gameplay::ads_blur`; aquí solo se extrae al mundo de render.
#[derive(Resource, Default, Clone, Debug)]
pub struct CharacterBlurMask(pub Option<Handle<Image>>);

/// Solo en el mundo de render: id de la textura de máscara actual.
#[derive(Resource, Default, Clone, Copy)]
struct ExtractedMask(Option<AssetId<Image>>);

pub struct CharacterBlurPlugin;

impl Plugin for CharacterBlurPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<CharacterBlur>::default(),
            UniformComponentPlugin::<CharacterBlur>::default(),
        ));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<ExtractedMask>()
            .add_systems(ExtractSchedule, extract_mask)
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(
                Render,
                (
                    prepare_pipelines.in_set(RenderSystems::Prepare),
                    prepare_bind_groups.in_set(RenderSystems::PrepareBindGroups),
                ),
            )
            .add_systems(
                Core3d,
                character_blur_node
                    .in_set(Core3dSystems::PostProcess)
                    .after(fullscreen_material_system::<crate::feel_postfx::FeelPostFx>)
                    // Antes del visor: si alguna vez coinciden, la mira se dibuja encima
                    // y el orden no depende del planificador.
                    .before(fullscreen_material_system::<crate::rifle_scope::RifleScope>)
                    // Tras los pases de Bevy: todos los que alternan texturas tienen que ir
                    // ordenados entre sí o se pierde un fotograma.
                    .after(bevy::post_process::motion_blur::motion_blur)
                    .after(bevy::post_process::bloom::bloom)
                    .before(tonemapping),
            );
    }
}

fn extract_mask(mask: Extract<Res<CharacterBlurMask>>, mut out: ResMut<ExtractedMask>) {
    out.0 = mask.0.as_ref().map(|handle| handle.id());
}

#[derive(Resource)]
struct CharacterBlurPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    variants: Variants<RenderPipeline, CharacterBlurSpecializer>,
}

struct CharacterBlurSpecializer;

#[derive(PartialEq, Eq, Hash, Clone, Copy, SpecializerKey)]
struct CharacterBlurPipelineKey {
    target_format: TextureFormat,
}

impl Specializer<RenderPipeline> for CharacterBlurSpecializer {
    type Key = CharacterBlurPipelineKey;

    fn specialize(
        &self,
        key: Self::Key,
        descriptor: &mut RenderPipelineDescriptor,
    ) -> Result<Canonical<Self::Key>, BevyError> {
        let fragment = descriptor.fragment_mut()?;
        fragment.set_target(
            0,
            ColorTargetState {
                format: key.target_format,
                blend: None,
                write_mask: ColorWrites::ALL,
            },
        );
        Ok(key)
    }
}

fn init_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "character_blur_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<CharacterBlur>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
            ),
        ),
    );
    let sampler = render_device.create_sampler(&SamplerDescriptor::default());
    let shader = asset_server.load("embedded://city_render/character_blur.wesl");
    let desc = RenderPipelineDescriptor {
        label: Some("character_blur_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    };
    commands.insert_resource(CharacterBlurPipeline {
        layout,
        sampler,
        variants: Variants::new(CharacterBlurSpecializer, desc),
    });
}

#[derive(Component)]
struct CharacterBlurPipelineId(CachedRenderPipelineId);

fn prepare_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<CharacterBlurPipeline>,
    views: Query<(Entity, &ExtractedView, Option<&CharacterBlur>), With<ExtractedCamera>>,
) -> Result<(), BevyError> {
    for (entity, view, blur) in &views {
        if blur.is_none() {
            commands.entity(entity).remove::<CharacterBlurPipelineId>();
            continue;
        }
        let key = CharacterBlurPipelineKey {
            target_format: view.target_format,
        };
        let pipeline_id = pipeline.variants.specialize(&pipeline_cache, key)?;
        commands.entity(entity).insert(CharacterBlurPipelineId(pipeline_id));
    }
    Ok(())
}

#[derive(Component)]
struct CharacterBlurBindGroup {
    a: (TextureViewId, BindGroup),
    b: (TextureViewId, BindGroup),
    mask: TextureViewId,
}

#[allow(clippy::too_many_arguments)]
fn prepare_bind_groups(
    mut commands: Commands,
    mut views: Query<(
        Entity,
        &ViewTarget,
        Option<&mut CharacterBlurBindGroup>,
        Option<&CharacterBlur>,
    )>,
    pipeline: Option<Res<CharacterBlurPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<CharacterBlur>>,
    render_device: Res<RenderDevice>,
    mask: Res<ExtractedMask>,
    gpu_images: Res<RenderAssets<GpuImage>>,
) {
    let Some(pipeline) = pipeline else { return };
    let Some(settings_binding) = settings_uniforms.uniforms().binding() else { return };
    let Some(mask_view) = mask.0.and_then(|id| gpu_images.get(id)).map(|image| &image.texture_view) else {
        return;
    };
    let mask_id = mask_view.id();

    for (entity, view_target, maybe_bind_groups, blur) in &mut views {
        if blur.is_none() {
            if maybe_bind_groups.is_some() {
                commands.entity(entity).remove::<CharacterBlurBindGroup>();
            }
            continue;
        }
        let make_bind_group = |texture: &TextureView| {
            (
                texture.id(),
                render_device.create_bind_group(
                    "character_blur_bind_group",
                    &pipeline_cache.get_bind_group_layout(&pipeline.layout),
                    &BindGroupEntries::sequential((
                        texture,
                        &pipeline.sampler,
                        settings_binding.clone(),
                        mask_view,
                    )),
                ),
            )
        };
        if let Some(mut bind_groups) = maybe_bind_groups {
            let changed = bind_groups.a.0 != view_target.main_texture_view().id()
                || bind_groups.b.0 != view_target.main_texture_other_view().id()
                || bind_groups.mask != mask_id;
            if changed {
                bind_groups.a = make_bind_group(view_target.main_texture_view());
                bind_groups.b = make_bind_group(view_target.main_texture_other_view());
                bind_groups.mask = mask_id;
            }
        } else {
            let a = make_bind_group(view_target.main_texture_view());
            let b = make_bind_group(view_target.main_texture_other_view());
            commands.entity(entity).insert(CharacterBlurBindGroup { a, b, mask: mask_id });
        }
    }
}

fn character_blur_node(
    view: ViewQuery<(
        &ViewTarget,
        &DynamicUniformIndex<CharacterBlur>,
        &CharacterBlurBindGroup,
        &CharacterBlurPipelineId,
    )>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (view_target, settings_index, bind_groups, pipeline_id) = view.into_inner();
    let Some(pipeline) = pipeline_cache.get_render_pipeline(pipeline_id.0) else {
        return;
    };
    let post_process = view_target.post_process_write();
    let source = post_process.source;
    let destination = post_process.destination;
    let (_, bind_group) = if bind_groups.a.0 == source.id() {
        &bind_groups.a
    } else {
        &bind_groups.b
    };
    let pass_descriptor = RenderPassDescriptor {
        label: Some("character_blur_pass"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    };
    let mut render_pass = ctx.command_encoder().begin_render_pass(&pass_descriptor);
    render_pass.set_pipeline(pipeline);
    render_pass.set_bind_group(0, bind_group, &[settings_index.index()]);
    render_pass.draw(0..3, 0..1);
}
