//! Bordes borrosos al ir deprisa (`speed_blur.wesl`). Se cuelga de la cámara;
//! sin el componente no cuesta nada.

use bevy::core_pipeline::{
    Core3dSystems,
    fullscreen_material::FullscreenMaterial,
    tonemapping::tonemapping,
};
use bevy::ecs::{
    schedule::{IntoScheduleConfigs, ScheduleConfigs},
    system::BoxedSystem,
};
use bevy::post_process::{bloom::bloom, motion_blur::motion_blur};
use bevy::prelude::*;
use bevy::render::{extract_component::ExtractComponent, render_resource::ShaderType, RenderApp};
use bevy::shader::ShaderRef;

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct SpeedBlur {
    /// x: fuerza [0, 1].
    pub params: Vec4,
}

impl FullscreenMaterial for SpeedBlur {
    fn fragment_shader() -> ShaderRef {
        "embedded://city_render/speed_blur.wesl".into()
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        // `ViewTarget::post_process_write` alterna las dos texturas al ejecutarse, pero los
        // command buffers se envían en orden de la programación: dos pases sin ordenar pueden
        // leer la textura equivocada (un fotograma perdido). Los efectos propios van después
        // de desenfoque de movimiento y bloom, en cadena y antes del revelado.
        system
            .in_set(Core3dSystems::PostProcess)
            .after(motion_blur)
            .after(bloom)
            .before(tonemapping)
    }
}
