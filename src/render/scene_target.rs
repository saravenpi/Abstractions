//! The native-resolution image the main game camera renders into.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::window::PrimaryWindow;

use super::lowres::window_changed;

/// Initial width in pixels before the first window resize arrives.
const INITIAL_WIDTH: u32 = 1280;

/// Initial height in pixels before the first window resize arrives.
const INITIAL_HEIGHT: u32 = 720;

/// Smallest target side in pixels: screen-space effects build mip chains that need a few levels.
const MIN_SIDE: u32 = 32;

/// The native-resolution render target image of the main game camera, shown over the window by
/// the UI camera with linear filtering.
#[derive(Resource, Debug, Clone)]
pub struct SceneTarget(pub Handle<Image>);

impl FromWorld for SceneTarget {
    /// Creates a target image with a linear sampler; the resize system fits it to the window.
    fn from_world(world: &mut World) -> Self {
        let mut image = Image::new_fill(
            Extent3d {
                width: INITIAL_WIDTH,
                height: INITIAL_HEIGHT,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0, 0, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST
            | TextureUsages::RENDER_ATTACHMENT;
        image.sampler = ImageSampler::linear();
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

/// Resizes the scene target image to match the window's physical pixel size.
fn resize_target(
    scene: Res<SceneTarget>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    let want = window.physical_size().max(UVec2::splat(MIN_SIDE));
    if images
        .get(&scene.0)
        .is_none_or(|image| image.size() == want)
    {
        return;
    }
    if let Some(mut image) = images.get_mut(&scene.0) {
        image.resize(Extent3d {
            width: want.x,
            height: want.y,
            depth_or_array_layers: 1,
        });
    }
}

/// Creates the scene target image and keeps it sized to the window.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<SceneTarget>()
        .add_systems(Update, resize_target.run_if(window_changed));
}
