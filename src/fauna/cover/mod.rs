//! Coverings: the material of each kind of surface an animal has near the camera, made of numbers
//! only. A relief map averages to grey at the low resolution the game renders, so a covering reads by
//! its gloss: fur is matt and cut into clumps by the fur texture, scales shine under a thin clear
//! coat, shell and chitin under a thick tight one, bare skin is satin, horn matt, wet tissue glossy,
//! an eye glassy, and a membrane lets light through. The colours and the marks stay in the mesh.

mod fur;
#[cfg(test)]
mod tests;
mod tune;

use bevy::prelude::*;

use crate::life::body::fine::Cover;

/// How a covering catches the light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    /// Perceptual roughness of the surface.
    pub rough: f32,
    /// Reflectance at normal incidence, on Bevy's scale.
    pub reflectance: f32,
    /// Strength and perceptual roughness of the clear coat over it.
    pub coat: (f32, f32),
    /// Share of the diffuse light that goes through it.
    pub through: f32,
}

/// Returns how `cover` catches the light.
pub fn finish(cover: Cover) -> Finish {
    match cover {
        Cover::Fur => tune::FUR,
        Cover::Scales => tune::SCALES,
        Cover::Skin => tune::SKIN,
        Cover::Shell => tune::SHELL,
        Cover::Horn => tune::HORN,
        Cover::Slick => tune::SLICK,
        Cover::Eye => tune::EYE,
        Cover::Membrane => tune::MEMBRANE,
    }
}

/// The materials of the coverings, each made the first time it is asked for.
#[derive(Debug, Default)]
pub struct Covers {
    /// Materials by the number of their covering.
    made: [Option<Handle<StandardMaterial>>; Cover::ALL.len()],
}

impl Covers {
    /// Returns the material of `cover`, added to `images` and `materials` the first time.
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

/// Returns the material of `cover`, white so the colours of the mesh show as they are. Fur adds its
/// texture to `images`.
pub fn material(cover: Cover, images: &mut Assets<Image>) -> StandardMaterial {
    let finish = finish(cover);
    let plain = StandardMaterial {
        perceptual_roughness: finish.rough,
        reflectance: finish.reflectance,
        clearcoat: finish.coat.0,
        clearcoat_perceptual_roughness: finish.coat.1,
        diffuse_transmission: finish.through,
        metallic: 0.0,
        ..default()
    };
    match cover {
        Cover::Fur => fur::material(images, plain),
        _ => plain,
    }
}
