//! Coverings: the material of each kind of surface an animal has near the camera, made of numbers
//! only. A relief map averages to grey at the low resolution the game renders, so a covering reads by
//! its gloss: fur is matt and cut into clumps by the fur texture, bare skin is matt too, scales carry
//! a faint sheen, shell, chitin and horn are semi-gloss, wet tissue is glossy, an eye glassy, and a
//! membrane lets light through. The colours and the marks stay in the mesh.
//!
//! A hide, the one skin of a whole animal, has no texture to read: its material (`pelt`) draws the
//! surface of its covering from where each point sits on the body at rest, in features large enough
//! to read: locks of fur, scales, folds, growth rings.

mod fur;
mod lit;
mod pelt;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_lit;
#[cfg(test)]
mod tests_pelt;
#[cfg(test)]
mod tests_warm;
mod tune;
mod warm;

use bevy::prelude::*;

pub use self::pelt::{HideMaterial, TuftMaterial, plugin};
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

/// The surface a hide material draws for a covering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relief {
    /// Number of the pattern in `hide.wesl`.
    pub kind: f32,
    /// Height of the relief, in features.
    pub depth: f32,
    /// Tone step between the dark and the light of the pattern, as a share of the colour.
    pub step: f32,
    /// Tone swing of the broad mottling, as a share of the colour.
    pub mottle: f32,
}

/// Returns the surface a hide material draws for `cover`.
pub fn relief(cover: Cover) -> Relief {
    match cover {
        Cover::Fur => tune::FUR_RELIEF,
        Cover::Scales => tune::SCALES_RELIEF,
        Cover::Skin => tune::SKIN_RELIEF,
        Cover::Shell => tune::SHELL_RELIEF,
        Cover::Horn => tune::HORN_RELIEF,
        Cover::Slick | Cover::Membrane => tune::SMOOTH_RELIEF,
        Cover::Eye => tune::EYE_RELIEF,
    }
}

/// The materials of the coverings, each made the first time it is asked for.
#[derive(Debug, Default)]
pub struct Covers {
    /// Materials of the parts by the number of their covering.
    made: [Option<Handle<StandardMaterial>>; Cover::ALL.len()],
    /// Materials of the hides by the number of their covering.
    hides: [Option<Handle<HideMaterial>>; Cover::ALL.len()],
    /// The material of the shells of fur over a hide.
    tufts: Option<Handle<TuftMaterial>>,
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

    /// Returns the material of a hide in `cover`, added to `materials` the first time.
    pub fn hide(
        &mut self,
        cover: Cover,
        materials: &mut Assets<HideMaterial>,
    ) -> Handle<HideMaterial> {
        self.hides[cover as usize]
            .get_or_insert_with(|| materials.add(pelt::hide(cover)))
            .clone()
    }

    /// Returns the material of the shells of fur over a hide, added to `materials` the first time.
    pub fn tufts(&mut self, materials: &mut Assets<TuftMaterial>) -> Handle<TuftMaterial> {
        self.tufts
            .get_or_insert_with(|| materials.add(pelt::tufts()))
            .clone()
    }
}

/// Returns the plain material of `cover`: its finish, white so the colours of the mesh show as
/// they are, with no texture.
pub fn plain(cover: Cover) -> StandardMaterial {
    let finish = finish(cover);
    StandardMaterial {
        perceptual_roughness: finish.rough,
        reflectance: finish.reflectance,
        clearcoat: finish.coat.0,
        clearcoat_perceptual_roughness: finish.coat.1,
        diffuse_transmission: finish.through,
        metallic: 0.0,
        ..default()
    }
}

/// Returns the material of a part in `cover`. Fur adds its texture to `images`.
pub fn material(cover: Cover, images: &mut Assets<Image>) -> StandardMaterial {
    match cover {
        Cover::Fur => fur::material(images, plain(cover)),
        _ => plain(cover),
    }
}
