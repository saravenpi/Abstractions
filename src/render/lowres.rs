//! The low-resolution image the game camera renders into. Every screen shows about
//! [`REFERENCE_ROWS`] rows of game pixels, each a square of a whole number of window pixels, so
//! every game pixel is drawn the same size and no row or column of pixels doubles: a fractional
//! stretch drew crawling lines across the picture as the view moved.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::window::PrimaryWindow;

use super::tune::REFERENCE_ROWS;

/// The render target image of the game camera, shown over the window by the UI camera with nearest
/// filtering, at the whole scale and crop of its [`Fit`].
#[derive(Resource, Debug, Clone)]
pub struct LowRes(pub Handle<Image>);

impl FromWorld for LowRes {
    /// Creates a small target image with a nearest sampler; the resize system fits it to the window.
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
        image.sampler = ImageSampler::nearest();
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
    /// Returns the fit for a window of `physical` pixels: the whole scale that keeps the rows
    /// nearest [`REFERENCE_ROWS`], and the image just big enough to cover the window at that
    /// scale, at least [`MIN_SIDE`] a side.
    pub fn of(physical: UVec2) -> Self {
        let window = physical.max(UVec2::ONE);
        let scale = ((window.y + REFERENCE_ROWS / 2) / REFERENCE_ROWS).max(1);
        let size = UVec2::new(window.x.div_ceil(scale), window.y.div_ceil(scale));
        let size = size.max(UVec2::splat(MIN_SIDE));
        let margin = (size * scale).saturating_sub(window) / 2;
        Self {
            size,
            scale,
            margin,
            window,
        }
    }

    /// Returns the part of the game image the window shows, in game pixels.
    pub fn shown(self) -> Rect {
        let min = self.margin.as_vec2() / self.scale as f32;
        Rect::from_corners(min, min + self.window.as_vec2() / self.scale as f32)
    }

    /// Returns where the whole game image lies on the window, in physical pixels from its top left
    /// corner: it starts a little before the corner and ends a little past the far one.
    pub fn cover(self) -> Rect {
        let min = -self.margin.as_vec2();
        Rect::from_corners(min, min + (self.size * self.scale).as_vec2())
    }
}

/// Whether the primary window changed this frame, such as its size or its scale factor on
/// another monitor.
pub fn window_changed(windows: Query<(), (With<PrimaryWindow>, Changed<Window>)>) -> bool {
    !windows.is_empty()
}

/// Resizes the target image when the window asks for another size.
fn resize_target(
    low: Res<LowRes>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    let want = Fit::of(window.physical_size()).size;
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
    app.init_resource::<LowRes>()
        .add_systems(Update, resize_target.run_if(window_changed));
}
