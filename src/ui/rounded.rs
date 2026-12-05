//! Pictures with rounded corners. Bevy UI cuts what leaves a node only to a rectangle, so a picture
//! that moves and turns inside a rounded window, such as the ground of the minimap, shows square
//! corners. [`RoundedImage`] draws an image cut to a rounded window fixed on the screen, whatever
//! the node it is drawn on does, and [`inside_rounded`] is the same cut for code that places marks.

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// Returns the share of a pixel at `point`, measured from the top left corner of a box of `size`
/// with corners rounded by `radius`, that lies inside the box, from 0 to 1, over an edge one
/// pixel wide. The shaders `rounded.wesl` and `backdrop.wesl` cut by the same rule.
pub fn inside_rounded(point: Vec2, size: Vec2, radius: f32) -> f32 {
    let extent = size * 0.5;
    let radius = radius.clamp(0.0, extent.min_element());
    let corner = (point - extent).abs() - extent + Vec2::splat(radius);
    let away = corner.max(Vec2::ZERO).length() + corner.max_element().min(0.0) - radius;
    (0.5 - away).clamp(0.0, 1.0)
}

/// Material that draws an image over its node, cut to a window with rounded corners that stays
/// where it is on the screen while the node moves or turns.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RoundedImage {
    /// The window, in physical pixels of the screen: left, top, right, bottom.
    #[uniform(0)]
    pub window: Vec4,
    /// The radius of the corners of the window in physical pixels, in x.
    #[uniform(1)]
    pub radius: Vec4,
    /// The image drawn.
    #[texture(2)]
    #[sampler(3)]
    pub image: Handle<Image>,
}

impl RoundedImage {
    /// Returns the window of a node of `size` physical pixels centred on `centre` with corners of
    /// `radius` physical pixels, as the material holds it.
    pub fn window(centre: Vec2, size: Vec2, radius: f32) -> (Vec4, Vec4) {
        let half = size * 0.5;
        let (low, high) = (centre - half, centre + half);
        (
            low.extend(high.x).extend(high.y),
            Vec4::new(radius, 0.0, 0.0, 0.0),
        )
    }
}

impl UiMaterial for RoundedImage {
    /// Points at the shader embedded in the binary.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/ui/rounded.wesl".into()
    }
}

/// Embeds the shader and registers the material where UI is rendered.
pub(super) fn plugin(app: &mut App) {
    if app.is_plugin_added::<bevy::ui_render::UiRenderPlugin>() {
        embedded_asset!(app, "rounded.wesl");
        app.add_plugins(UiMaterialPlugin::<RoundedImage>::default());
    }
}
