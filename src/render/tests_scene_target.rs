//! Tests of the native-resolution scene target: initial format, linear sampler, resizing to
//! the window's physical pixels and clamping tiny windows.

use bevy::asset::AssetPlugin;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::window::{PrimaryWindow, WindowResolution};

use super::SceneTarget;

/// Returns a headless app with image assets and the scene target plugin.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .add_plugins(super::scene_target::plugin);
    app
}

/// Returns the current size in pixels of the scene target image in `app`.
fn target_size(app: &App) -> UVec2 {
    let target = app.world().resource::<SceneTarget>();
    app.world()
        .resource::<Assets<Image>>()
        .get(&target.0)
        .expect("scene target image")
        .size()
}

/// The initial scene target starts at 1280x720 with sRGB color, render-target usages and linear
/// sampling.
#[test]
fn initial_target_is_linear_srgb_render_target() {
    let app = app();
    let target = app.world().resource::<SceneTarget>();
    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&target.0)
        .expect("scene target image");
    assert_eq!(image.size(), UVec2::new(1280, 720));
    assert_eq!(image.sampler, ImageSampler::linear());
    assert_eq!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb
    );
    let expected =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    assert_eq!(image.texture_descriptor.usage, expected);
}

/// The scene target follows the primary window's physical pixel dimensions and clamps tiny windows
/// to at least 32 pixels on each side.
#[test]
fn target_resizes_to_physical_window_and_clamps_minimum() {
    let mut app = app();
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(2560, 1600).with_scale_factor_override(2.0),
            ..default()
        },
        PrimaryWindow,
    ));
    app.update();
    assert_eq!(target_size(&app), UVec2::new(2560, 1600));
    let mut windows = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>();
    windows.single_mut(app.world_mut()).unwrap().resolution = WindowResolution::new(10, 20);
    app.update();
    assert_eq!(target_size(&app), UVec2::splat(32));
}
