//! The game camera render target, sized to the window at the configured render scale and
//! upscaled with bilinear filtering.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::window::PrimaryWindow;

use crate::settings::{Persistent, Settings};

/// The render target image of the game camera, sized natively to the window.
#[derive(Resource, Debug, Clone)]
pub struct LowRes(pub Handle<Image>);

impl FromWorld for LowRes {
    /// Creates a target image with a linear sampler; the resize system fits it to the window.
    fn from_world(world: &mut World) -> Self {
        let mut image = Image::new_fill(
            Extent3d {
                width: 960,
                height: 540,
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

/// Smallest target side: screen-space effects build mip chains that need a few levels.
const MIN_SIDE: u32 = 32;

/// How the game image fits a window of physical pixels: each game pixel is a square of a whole
/// number of window pixels, and the image covers the window, centred, its overflow cut off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    /// Size of the game image, in game pixels.
    pub size: UVec2,
    /// Window pixels across one game pixel, a whole number.
    pub scale: u32,
    /// Window pixels the image reaches past the left and top edges of the window, in pixels.
    pub margin: UVec2,
    /// Size of the window, in physical pixels.
    pub window: UVec2,
}

impl Fit {
    /// Returns the fit for a window of `physical` pixels scaled by `scale` (`0.25..=1.0`), with
    /// each side at least [`MIN_SIDE`].
    pub fn of(physical: UVec2, scale: f32) -> Self {
        let window = physical.max(UVec2::ONE);
        let factor = scale.clamp(0.25, 1.0);
        let size = (window.as_vec2() * factor)
            .round()
            .as_uvec2()
            .max(UVec2::splat(MIN_SIDE));
        Self {
            size,
            scale: 1,
            margin: UVec2::ZERO,
            window,
        }
    }

    /// Returns the part of the game image the window shows, in image texels.
    pub fn shown(self) -> Rect {
        Rect::from_corners(Vec2::ZERO, self.size.as_vec2())
    }

    /// Returns where the game image lies on the window, in physical pixels from its top left
    /// corner.
    pub fn cover(self) -> Rect {
        Rect::from_corners(Vec2::ZERO, self.window.as_vec2())
    }
}

/// Whether the primary window changed this frame, such as its size or its scale factor on
/// another monitor.
pub fn window_changed(windows: Query<(), (With<PrimaryWindow>, Changed<Window>)>) -> bool {
    !windows.is_empty()
}

/// Whether the settings resource exists and changed this frame.
fn scale_changed(settings: Option<Res<Persistent<Settings>>>) -> bool {
    settings.is_some_and(|settings| settings.is_changed())
}

/// Resizes the target image when the window or render scale asks for another size.
fn resize_target(
    low: Res<LowRes>,
    window: Single<&Window, With<PrimaryWindow>>,
    settings: Option<Res<Persistent<Settings>>>,
    mut images: ResMut<Assets<Image>>,
) {
    let scale = settings.map_or(1.0, |s| s.graphics.render_scale.factor());
    let want = Fit::of(window.physical_size(), scale).size;
    if images.get(&low.0).is_none_or(|image| image.size() == want) {
        return;
    }
    if let Some(mut image) = images.get_mut(&low.0) {
        image.resize(Extent3d {
            width: want.x,
            height: want.y,
            depth_or_array_layers: 1,
        });
    }
}

/// Creates the target image and keeps it sized.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<LowRes>().add_systems(
        Update,
        resize_target.run_if(window_changed.or_else(scale_changed)),
    );
}
