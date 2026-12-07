//! Applies saved settings to the window, audio and renderer whenever they change.

use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};

use super::{Persistent, Settings};
use crate::render::{Fit, GameCamera, LowRes, configure_camera, set_fov};

/// Applies vsync and fullscreen to the primary window.
fn apply_window(
    settings: Res<Persistent<Settings>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    window.present_mode = match settings.graphics.vsync {
        true => PresentMode::AutoVsync,
        false => PresentMode::AutoNoVsync,
    };
    window.mode = match settings.graphics.fullscreen {
        true => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        false => WindowMode::Windowed,
    };
}

/// Applies the master volume.
fn apply_audio(settings: Res<Persistent<Settings>>, mut volume: ResMut<GlobalVolume>) {
    volume.volume = Volume::Linear(settings.audio.master.clamp(0.0, 1.0));
}

/// Applies the field of view, bloom and anti-aliasing to the game camera, and resizes the
/// render target for the active render scale. Ambient occlusion is set once when the camera is
/// born, so its setting applies at the next world load.
///
/// Shadows and fog distance follow the settings through the lighting and fog systems.
fn apply_graphics(
    settings: Res<Persistent<Settings>>,
    mut commands: Commands,
    mut cameras: Query<(Entity, &mut Projection), With<GameCamera>>,
) {
    for (camera, mut projection) in &mut cameras {
        configure_camera(&mut commands, camera, &settings.graphics);
        set_fov(&mut projection, settings.graphics.fov);
    }
}

/// Resizes the render target image to match the active render scale whenever settings change.
fn apply_scale(
    settings: Res<Persistent<Settings>>,
    low: Option<Res<LowRes>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(low), Ok(window), Some(mut images)) = (low, windows.single(), images) else {
        return;
    };
    let want = Fit::of(
        window.physical_size(),
        settings.graphics.render_scale.factor(),
    )
    .size;
    if let Some(mut image) = images.get_mut(&low.0)
        && image.size() != want
    {
        image.resize(Extent3d {
            width: want.x,
            height: want.y,
            depth_or_array_layers: 1,
        });
    }
}

/// Registers the apply systems, which also run once on the first frame.
pub(super) fn plugin(app: &mut App) {
    let changed = resource_changed::<Persistent<Settings>>;
    app.add_systems(
        Update,
        (apply_window, apply_audio, apply_graphics, apply_scale).run_if(changed),
    );
}
