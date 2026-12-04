//! Software orthographic isometric 3D z-buffered thumbnail renderer and UI image cache: each model
//! is drawn finer than its picture, lit by its finish, and averaged down to soft edges.

mod finish;
mod raster;
mod shade;

use std::marker::PhantomData;

use bevy::asset::RenderAssetUsages;
use bevy::asset::uuid::Uuid;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::ComputedNode;
use bevy::window::PrimaryWindow;

use super::glyph::snap;
use super::models::ItemPreview;
use super::tune::TURNS;
use crate::ui::reach;
use finish::picture;
use raster::raster_tris;

/// Distinct top-16-bit prefix separating 3D item thumbnails from 2D tool silhouettes.
const KIN3D: u128 = 0x91E4_0000_0000_0000 << 64;

/// UI node displaying a cached isometric 3D thumbnail of `item`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Preview3d {
    /// Item descriptor to rasterize.
    pub item: ItemPreview,
    /// Target square size in logical UI pixels.
    pub size: f32,
    /// Adds a 1–2 px dark silhouette outline/shadow when drawn over live 3D views.
    pub shadow: bool,
    /// The step of its turn about the upright, out of [`TURNS`]: 0 at rest.
    pub turn: u8,
}

/// Renders an isometric sRGB RGBA8 byte buffer (`pixels x pixels`) for `item`, turned `turn`
/// steps of [`TURNS`] about the upright.
pub fn render_preview(item: &ItemPreview, pixels: u32, shadow_reach: u32, turn: u8) -> Vec<u8> {
    let tris = item.tris();
    let yaw = std::f32::consts::TAU * f32::from(turn) / f32::from(TURNS);
    let size = pixels.max(8) as usize;
    picture(&raster_tris(&tris, size, yaw), size, shadow_reach as usize)
}

/// Returns the deterministic cached Bevy image handle for `item` at `(pixels, shadow_reach)`,
/// turned `turn` steps.
pub fn handle_3d(item: &ItemPreview, pixels: u32, shadow_reach: u32, turn: u8) -> Handle<Image> {
    let key = KIN3D
        | (u128::from(turn) << 88)
        | (u128::from(item.code() & 0x0000_FFFF_FFFF_FFFF) << 40)
        | (u128::from(shadow_reach & 0xFF) << 32)
        | u128::from(pixels);
    Handle::Uuid(Uuid::from_u128(key), PhantomData)
}

/// Builds a nearest-sampled Bevy `Image` for `item`, turned `turn` steps.
fn preview_image(item: &ItemPreview, pixels: u32, shadow_reach: u32, turn: u8) -> Image {
    let size = Extent3d {
        width: pixels.max(8),
        height: pixels.max(8),
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        render_preview(item, pixels, shadow_reach, turn),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Spawns a UI image node displaying the 3D isometric thumbnail of `item`.
pub fn preview_badge(item: ItemPreview, size: f32, shadow: bool) -> impl Bundle {
    let room = Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let unseen = ImageNode {
        color: Color::NONE,
        ..default()
    };
    (
        room,
        children![(
            Preview3d {
                item,
                size,
                shadow,
                turn: 0,
            },
            unseen,
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            }
        )],
    )
}

/// Query for [`Preview3d`] nodes needing thumbnail rasterization.
type PreviewQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Preview3d,
        &'static ComputedNode,
        &'static mut ImageNode,
        &'static mut Node,
    ),
    Or<(Changed<Preview3d>, Changed<ComputedNode>)>,
>;

/// Returns the scale of the pixels of `computed` to its logical pixels, or `screen` while the
/// node is not laid out yet: a node spawned this frame is painted at the scale it will show at.
fn scale_of(computed: &ComputedNode, screen: f32) -> f32 {
    match computed.size == Vec2::ZERO {
        true => screen,
        false => 1.0 / computed.inverse_scale_factor.max(f32::EPSILON),
    }
}

/// The scale of the window and of the interface, which a node not laid out yet will show at.
type Screen<'w, 's> = (
    Option<Single<'w, 's, &'static Window, With<PrimaryWindow>>>,
    Option<Res<'w, UiScale>>,
);

/// Rasterizes and assigns cached 3D thumbnails whenever a [`Preview3d`] node appears, turns or rescales.
/// A node is painted in the frame it appears, at the scale it will show at, so it never shows
/// blank.
pub(crate) fn paint_previews(
    mut nodes: PreviewQuery,
    mut images: ResMut<Assets<Image>>,
    (window, ui): Screen,
) {
    let window = window.map_or(1.0, |window| window.scale_factor());
    let screen = window * ui.map_or(1.0, |ui| ui.0);
    for (preview, computed, mut shown, mut node) in &mut nodes {
        let scale = scale_of(computed, screen);
        let (pixels, logical) = snap(preview.size, scale);
        let reach_px = [0, reach(scale) as u32][usize::from(preview.shadow)];
        let wanted = handle_3d(&preview.item, pixels, reach_px, preview.turn);
        if !images.contains(wanted.id()) {
            let image = preview_image(&preview.item, pixels, reach_px, preview.turn);
            let _ = images.insert(wanted.id(), image);
        }
        if shown.image != wanted {
            (shown.image, shown.color) = (wanted, Color::WHITE);
        }
        if node.width != px(logical) {
            (node.width, node.height) = (px(logical), px(logical));
        }
    }
}
