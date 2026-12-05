//! Bricks: 16 by 16 by 16 lattice points of a region, each a signed distance to the ground surface in
//! 1/32 of a cell, negative in solid ground, and a material.

use bevy::prelude::*;

use super::tune::{BRICK, BRICK_POINTS};

/// What solid ground is made of, as a point stores it.
pub mod matter {
    /// Ground near the original surface, drawn in the colour of the land around it.
    pub const TOP: u8 = 0;
    /// Soil under the surface.
    pub const SOIL: u8 = 1;
    /// The stone of the planet under the soil.
    pub const STONE: u8 = 2;
}

/// The points of one brick: 8 KB.
#[derive(Clone, Debug, PartialEq)]
pub struct Brick {
    /// Signed distance of each point, in 1/32 of a cell, negative inside solid ground.
    pub d: Box<[i8; BRICK_POINTS]>,
    /// Material of each point.
    pub m: Box<[u8; BRICK_POINTS]>,
}

/// Returns the index of point `p` of a brick, each coordinate from 0 to 15.
pub fn index(p: IVec3) -> usize {
    ((p.x * BRICK + p.y) * BRICK + p.z) as usize
}

/// Returns the lattice point of the low corner of brick `brick`.
pub fn origin(brick: IVec3) -> IVec3 {
    brick * BRICK
}

/// Returns the brick that holds lattice point `p`.
pub fn holding(p: IVec3) -> IVec3 {
    p.div_euclid(IVec3::splat(BRICK))
}

impl Brick {
    /// Builds brick `brick` from `ground`, the distance and material of each lattice point.
    pub fn of(brick: IVec3, ground: impl Fn(IVec3) -> (i8, u8)) -> Self {
        let mut made = Self {
            d: Box::new([0; BRICK_POINTS]),
            m: Box::new([0; BRICK_POINTS]),
        };
        let low = origin(brick);
        for at in points() {
            let (d, m) = ground(low + at);
            made.d[index(at)] = d;
            made.m[index(at)] = m;
        }
        made
    }

    /// Returns the distance and the material of point `at` of the brick.
    pub fn get(&self, at: IVec3) -> (i8, u8) {
        let i = index(at);
        (self.d[i], self.m[i])
    }
}

/// Returns every point of a brick, from its low corner.
pub fn points() -> impl Iterator<Item = IVec3> {
    (0..BRICK)
        .flat_map(|x| (0..BRICK).flat_map(move |y| (0..BRICK).map(move |z| IVec3::new(x, y, z))))
}
