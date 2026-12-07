//! A mineral node: crystals of the habit of its mineral growing out of a lump of dark host rock, the lump
//! half sunk in the rock it grows from. Its faces carry the mark of the mineral, the lump as host rock and
//! the crystals as the mineral itself, so the stone surface shows ore specks in the lump and the grain of the
//! mineral on its crystals.

use bevy::prelude::*;

use super::Facet;
use super::blob::{Blob, cuts};
use super::habit::{Grown, grow};
use crate::world::propmesh::tune::HOST_LUMP;
use crate::world::rocks::Mineral;
use crate::world::shapes::{FlatMesh, shade};

/// sRGB colour of the host rock a node grows from: a dark grey country rock.
const HOST: [f32; 3] = [0.3, 0.29, 0.28];

/// Returns the seed of variant `variant` of the node of `mineral`.
fn seed(mineral: Mineral, variant: usize) -> u32 {
    (mineral as u32 + 1).wrapping_mul(0x9E37_79B9) ^ (variant as u32 + 1).wrapping_mul(0x2545_F491)
}

/// Builds variant `variant` of the node of `mineral`, whole or broken, growing up its Y axis from the plane
/// `y = 0`.
pub fn cluster(mineral: Mineral, variant: usize, whole: bool) -> FlatMesh {
    let seed = seed(mineral, variant);
    let mut m = FlatMesh::default();
    let host = |f: &Facet| shade(HOST, 0.9 + 0.05 * (f.corner % 3) as f32);
    let lump = Blob {
        centre: Vec3::ZERO,
        radii: Vec3::from_array(HOST_LUMP),
        level: 0,
        wobble: 0.12,
        seed,
        cuts: cuts(seed, 2, [0.62, 0.75], 0.3),
    };
    lump.add(&mut m, &host);
    let from = m.corners();
    let tone = mineral.srgb();
    grow(&mut m, mineral.look().habit, &Grown { seed, tone, whole });
    m.mark(0, mineral, false);
    m.mark(from, mineral, true);
    m
}
