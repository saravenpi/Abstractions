//! Fullscreen post-process that bands the colors of the low-resolution 3D view, with a dither of
//! interleaved gradient noise that softens toward the true colour on bright surfaces.

use bevy::asset::embedded_asset;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::core_pipeline::{Core3dSystems, schedule::Core3d};
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs, ScheduleLabel, SystemCondition};
use bevy::ecs::system::BoxedSystem;
use bevy::prelude::*;
use bevy::render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType};
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;

use super::lowres::{Fit, window_changed};
use super::tune::LEVELS;

/// Colour banding of a camera. It runs on the camera's own low-resolution target, so it shades
/// one fragment per game pixel and its dither stays on the game pixels whatever the window size.
#[derive(Component, ExtractComponent, Clone, Copy, Debug, ShaderType)]
#[extract_app(RenderApp)]
pub struct Pixelate {
    /// Number of color levels per channel.
    pub levels: f32,
    /// Share of the banding and dither kept, from 0 to 1: a game pixel as small as a window
    /// pixel shows its dither as grain, so the banding fades out there.
    pub fade: f32,
}

impl Pixelate {
    /// Returns the banding for game pixels `scale` window pixels wide: all of it from 2 up,
    /// none at 1.
    pub fn at(scale: u32) -> Self {
        Self {
            levels: LEVELS,
            fade: scale.saturating_sub(1).min(1) as f32,
        }
    }
}

impl Default for Pixelate {
    /// Returns the banding of the fixed look, [`LEVELS`] levels per channel, at full strength.
    fn default() -> Self {
        Self::at(2)
    }
}

impl FullscreenMaterial for Pixelate {
    /// Points at the shader embedded in the binary.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/render/pixelate.wgsl".into()
    }

    /// Runs the effect in the 3D schedule.
    fn schedule() -> impl ScheduleLabel + Clone {
        Core3d
    }

    /// Runs after tonemapping so banding happens on display colors.
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }
}

/// Run condition: a camera got or changed its banding.
fn renewed(looks: Query<(), Changed<Pixelate>>) -> bool {
    !looks.is_empty()
}

/// Sets the banding of every camera to the pixel scale the window fits at, written only where it
/// differs.
fn follow(window: Single<&Window, With<PrimaryWindow>>, mut looks: Query<&mut Pixelate>) {
    let want = Pixelate::at(Fit::of(window.physical_size()).scale);
    for mut look in &mut looks {
        if look.fade != want.fade {
            look.fade = want.fade;
        }
    }
}

/// Embeds the shader and registers the post-process.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "pixelate.wgsl");
    app.add_plugins(FullscreenMaterialPlugin::<Pixelate>::default())
        .add_systems(Update, follow.run_if(window_changed.or_eager(renewed)));
}
