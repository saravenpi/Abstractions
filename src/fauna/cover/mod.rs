//! Coverings: the material of each kind of surface an animal has near the camera. Fur is shells cut
//! into clumps by the fur texture. Scales, bare skin, shell, horn and wet tissue each get a relief
//! baked once into a tint, a normal map and a roughness map that repeat over the body; the colours and
//! the large marks stay in the mesh. An eye is plain and glossy.

mod bake;
mod fur;
mod relief;
#[cfg(test)]
mod tests;

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use crate::life::body::fine::Cover;

/// How the relief of a covering is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    /// Depth of the relief, in hundredths of a repeat.
    pub depth: f32,
    /// Share of its colour a surface loses in the deepest hollows.
    pub shade: f32,
    /// Roughness in the hollows and on the crests.
    pub rough: [f32; 2],
}

/// Returns how the relief of `cover` is drawn: fur is matt, scales and shell shine on their crests.
pub fn finish(cover: Cover) -> Finish {
    let (depth, shade, rough) = match cover {
        Cover::Fur => (2.0, 0.35, [0.95, 0.8]),
        Cover::Scales => (3.0, 0.55, [0.8, 0.5]),
        Cover::Skin => (2.5, 0.4, [0.85, 0.6]),
        Cover::Shell => (2.0, 0.25, [0.7, 0.45]),
        Cover::Horn => (1.5, 0.25, [0.75, 0.5]),
        Cover::Slick | Cover::Eye => (0.6, 0.05, [0.6, 0.42]),
    };
    Finish {
        depth,
        shade,
        rough,
    }
}

/// The materials of the coverings, each made the first time it is asked for.
#[derive(Debug, Default)]
pub struct Covers {
    /// Materials by the number of their covering.
    made: [Option<Handle<StandardMaterial>>; Cover::ALL.len()],
}

impl Covers {
    /// Returns the material of `cover`, baked and added to `images` and `materials` the first time.
    pub fn paint(
        &mut self,
        cover: Cover,
        (images, materials): (&mut Assets<Image>, &mut Assets<StandardMaterial>),
    ) -> Handle<StandardMaterial> {
        self.made[cover as usize]
            .get_or_insert_with(|| materials.add(material(cover, images)))
            .clone()
    }
}

/// Returns the material of `cover` with its maps added to `images`. The tint of the maps is made up
/// for, so a surface is as bright on average as the plain material drawn from afar.
fn material(cover: Cover, images: &mut Assets<Image>) -> StandardMaterial {
    if cover == Cover::Fur {
        return fur::material(images);
    }
    if cover == Cover::Eye {
        return StandardMaterial {
            perceptual_roughness: 0.1,
            reflectance: 0.6,
            ..default()
        };
    }
    let finish = finish(cover);
    let maps = bake::maps(cover, &finish);
    let lift = 1.0 / (1.0 - 0.5 * finish.shade);
    let linear = TextureFormat::Rgba8Unorm;
    StandardMaterial {
        base_color: Color::linear_rgb(lift, lift, lift),
        base_color_texture: Some(images.add(bake::image(maps.tint, TextureFormat::Rgba8UnormSrgb))),
        normal_map_texture: Some(images.add(bake::image(maps.normal, linear))),
        metallic_roughness_texture: Some(images.add(bake::image(maps.rough, linear))),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        ..default()
    }
}
