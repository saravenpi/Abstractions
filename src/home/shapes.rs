//! Shapes beyond the upright box and the square bar: a box turned any way, and an eight-sided drum.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::block::Block;
use super::soup::{BOX_FACES, Rgb, Soup};

/// Sides of a drum.
const SIDES: usize = 8;

impl Soup {
    /// Adds the closed box `block`, turned as it is.
    pub fn block(&mut self, block: Block, rgb: Rgb) {
        let corners = block.corners();
        for face in BOX_FACES {
            let p = face.map(|i| corners[i]);
            self.quad(p, (p[0] + p[2]) * 0.5 - block.at, rgb);
        }
        self.body(block);
    }

    /// Adds an upright eight-sided drum of `radius` and `height` whose base is centred on `foot`,
    /// closed at both ends, with the box around it as its body.
    pub fn drum(&mut self, foot: Vec3, radius: f32, height: f32, rgb: Rgb) {
        let rim = |i: usize| {
            let turn = (i % SIDES) as f32 * TAU / SIDES as f32;
            foot + Vec3::new(turn.cos(), 0.0, turn.sin()) * radius
        };
        let top = Vec3::Y * height;
        for i in 0..SIDES {
            let (a, b) = (rim(i), rim(i + 1));
            self.quad([a, b, b + top, a + top], (a + b) * 0.5 - foot, rgb);
            self.tri([foot, a, b], Vec3::NEG_Y, rgb);
            self.tri([foot + top, a + top, b + top], Vec3::Y, rgb);
        }
        let reach = Vec3::new(radius, 0.0, radius);
        self.body(Block::between(foot - reach, foot + reach + top));
    }
}
