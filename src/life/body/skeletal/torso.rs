//! Torso outlines: a round ball, drawn long and low as a barrel, a heavy box, a teardrop that narrows
//! to its hips, a back humped over the shoulders, and a domed shell over the back.

use bevy::math::Vec3;

use super::super::frame::aim;
use super::super::make::Make;
use super::super::piece::piece;
use super::super::{FeatureKind, Part, PartKind, ShapeKind};

/// The outline of a torso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trunk {
    /// One ball: round, or a barrel when its builder draws it long and low.
    Round,
    /// A box with round edges: the heavy body of a rhino, a boar or a bear.
    Box,
    /// A ball with hips behind it that narrow to the rump: deep in the chest, slim behind.
    Teardrop,
    /// A ball with a hump over the shoulders: a back that falls from the withers to the rump.
    Humped,
}

impl Trunk {
    /// Returns the torso part of this outline with extent `extent`.
    pub fn part(self, extent: Vec3) -> Part {
        let shape = match self {
            Self::Box => ShapeKind::Block,
            _ => ShapeKind::Ball,
        };
        piece(PartKind::Torso, shape, extent)
    }
}

/// Returns an outline drawn with the weights `odds` of round, box, teardrop and humped.
pub fn draw(m: &mut Make, odds: [u32; 4]) -> Trunk {
    let trunks = [Trunk::Round, Trunk::Box, Trunk::Teardrop, Trunk::Humped];
    let mut roll = m.rng.below(odds.iter().sum::<u32>().max(1));
    for (trunk, odd) in trunks.into_iter().zip(odds) {
        if roll < odd {
            return trunk;
        }
        roll -= odd;
    }
    Trunk::Round
}

/// Adds what the outline `trunk` puts on `torso` of extent `extent`, if it fits: the narrowing hips of
/// a teardrop or the hump of a humped back.
pub fn dress(m: &mut Make, torso: u8, extent: Vec3, trunk: Trunk) {
    if !m.kit.fits(1) {
        return;
    }
    let extra = match trunk {
        Trunk::Teardrop => rump(extent),
        Trunk::Humped => hump(extent, m.vary(0.15)),
        Trunk::Round | Trunk::Box => return,
    };
    m.kit.add(Some(torso), extra);
}

/// Returns hips that hang back from the middle of a torso of extent `extent` and narrow to the rump.
fn rump(extent: Vec3) -> Part {
    let size = Vec3::new(0.78 * extent.x, 0.6 * extent.z, 0.72 * extent.y);
    piece(PartKind::Pelvis, ShapeKind::Taper, size)
        .at(Vec3::new(0.0, 0.05 * extent.y, 0.18 * extent.z))
        .turned(aim(Vec3::new(0.0, -0.3, 1.0)))
        .of(0, 0.45)
}

/// Returns a hump over the shoulders of a torso of extent `extent`, `scale` times its plain height.
fn hump(extent: Vec3, scale: f32) -> Part {
    let size = Vec3::new(0.62 * extent.x, 0.7 * extent.y * scale, 0.5 * extent.z);
    piece(PartKind::Torso, ShapeKind::Ball, size).at(Vec3::new(
        0.0,
        0.4 * extent.y,
        -0.18 * extent.z,
    ))
}

/// Adds a domed shell over the back of `torso` of extent `extent`, if it fits: the carapace of a
/// tortoise or the banded armour of an armadillo, wider and longer than the body, its belly bare.
pub fn shell(m: &mut Make, torso: u8, extent: Vec3) {
    if !m.kit.fits(1) {
        return;
    }
    let size = extent * Vec3::new(1.16, 0.9, 1.1);
    let dome = piece(PartKind::Plate, ShapeKind::Ball, size).at(Vec3::Y * 0.3 * extent.y);
    m.kit.add(Some(torso), dome.of(1, 1.0));
    m.kit.feature(FeatureKind::Plate, size.z, 1);
}
