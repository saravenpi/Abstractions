//! The collider of a grown plant that is solid all through: a stalk and cap or a crystal lattice
//! blocks a body wherever its stalks, caps or shards stand, not only at a trunk in its middle.

use bevy::prelude::*;

use super::book::{look, soup};

/// Share of its height under which the parts of a plant solid all through block a body walking
/// into it: a robot passes under the top cap and the tips of the tallest shards.
const BAND: f32 = 0.7;

/// The architectures solid all through: the stalk and cap, and the crystal lattice.
const WHOLE: [u8; 2] = [5, 7];

/// Returns the radius and the height in metres, at the reference size of its mesh, of the upright
/// cylinder that holds every part of the grown plant of placement variant `variant` under [`BAND`]
/// of its height, when that plant is solid all through. Nothing for every other plant, whose
/// collider is its trunk.
pub fn spread(variant: u16) -> Option<[f32; 2]> {
    let arch = look(variant)?.dials.architecture;
    if !WHOLE.contains(&arch) {
        return None;
    }
    let soup = soup(variant)?;
    let top = soup.positions.iter().map(|p| p[1]).fold(0.0, f32::max) * BAND;
    let low = soup
        .positions
        .iter()
        .filter(|p| (0.0..=top).contains(&p[1]));
    let radius = low
        .map(|p| Vec2::new(p[0], p[2]).length())
        .reduce(f32::max)?;
    Some([radius, top])
}
