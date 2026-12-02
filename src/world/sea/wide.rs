//! The wide sea floor map: the depth of the height model out to where the near sea ends, so the sea knows
//! deep water from shallow without looking at the terrain mesh drawn under it.
//!
//! The fine map reaches 120 m. Beyond it the shader used to read the depth of the water from the depth
//! buffer, that is from whatever mesh was loaded below: a chunk that came late, or a coarse one, changed
//! how clear the water was. This map has the layout of the fine one with texels [`STRIDE`] times wider. It
//! is read from the ground itself, costs a row of texels every 32 m of travel, and reads deep water until
//! it is filled, so water is never clear over ground it has not seen.

use bevy::prelude::*;

use super::bed::Bed;
use super::depth::TEXEL;
use super::floor::SeaFloor;

/// Fine texels between two texels of the wide map: one every 32 m, 4 km across.
pub const STRIDE: i32 = 16;

/// Half the side of the wide map in metres.
#[cfg(test)]
pub const HALF: f32 = (super::depth::SIZE / 2 * STRIDE) as f32 * TEXEL;

/// A bed read every [`STRIDE`] texels of the bed it wraps.
struct Sparse<'a, B>(&'a B);

impl<B: Bed> Bed for Sparse<'_, B> {
    /// Reads the bed at wide texel `texel`.
    fn texel(&self, texel: IVec2) -> [u8; 4] {
        self.0.texel(texel * STRIDE)
    }
}

/// The wide depth map of the sea entity, following the focus.
#[derive(Component, Debug, Clone)]
pub struct WideFloor(SeaFloor);

impl WideFloor {
    /// Creates an empty map that reads as deep water everywhere.
    pub fn new(images: &mut Assets<Image>) -> Self {
        Self(SeaFloor::new(images))
    }

    /// Returns the image for the water material.
    pub fn image(&self) -> Handle<Image> {
        self.0.image()
    }

    /// Returns the sea coordinates of the map center, for the shader to fade the map out at its rim.
    pub fn origin(&self) -> Vec2 {
        self.0.origin().truncate().truncate() * STRIDE as f32
    }

    /// Forgets every sample, for a map whose chart was replaced.
    pub fn restart(&mut self) {
        self.0.restart();
    }

    /// Centers the map on sea coordinates `at` and samples `bed` for a budget of the texels that
    /// scrolled in.
    pub fn follow(&mut self, at: Vec2, bed: &impl Bed, images: &mut Assets<Image>) {
        let centre = (at / (TEXEL * STRIDE as f32)).round().as_ivec2();
        self.0.follow(centre, &Sparse(bed), images);
    }
}

#[cfg(test)]
#[path = "tests_wide.rs"]
mod tests;
