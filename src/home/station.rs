//! The home station: the service canopy beside the landing pad. Under its roof of solar cells stand
//! the charging dock of the robots.

#[cfg(test)]
use bevy::math::Affine3A;
use bevy::prelude::*;

use super::draft::Draft;
use super::glow::Glow;
#[cfg(test)]
use super::lot::Lot;
use super::paint::{DARK, HAZARD, HULL, PANEL, SOLAR, TRIM};
use super::tune::STATION;

/// Where the posts of the canopy stand, right and back of the centre of the station.
pub const POSTS: [Vec2; 6] = [
    Vec2::new(-2.7, -1.9),
    Vec2::new(0.0, -1.9),
    Vec2::new(2.7, -1.9),
    Vec2::new(2.7, 1.9),
    Vec2::new(0.0, 1.9),
    Vec2::new(-2.7, 1.9),
];

/// Height in metres of the underside of the canopy and of the bench top.
const HEIGHTS: (f32, f32) = (2.6, 0.85);

/// Where the legs of the bench stand.
const BENCH: [Vec2; 4] = [
    Vec2::new(-1.5, -1.75),
    Vec2::new(1.4, -1.75),
    Vec2::new(1.4, -1.25),
    Vec2::new(-1.5, -1.25),
];

/// Returns the pose of the station on `lot`, in the frame of the base.
#[cfg(test)]
pub fn pose(lot: &Lot) -> Affine3A {
    lot.stand(STATION, &POSTS, 0.0)
}

/// Adds the six posts and the canopy with its top of solar cells.
fn shelter(draft: &mut Draft) {
    let top = HEIGHTS.0;
    for post in POSTS {
        draft.leg(post, top, 0.07, TRIM);
    }
    draft.deck(
        Vec3::new(-3.1, top, -2.3),
        Vec3::new(3.1, top + 0.12, 2.3),
        HULL,
    );
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(-2.8, top + 0.12, -2.0),
            Vec3::new(2.8, top + 0.15, 2.0),
            SOLAR,
        );
        soup.slab(
            Vec3::new(-3.1, top - 0.1, -2.3),
            Vec3::new(3.1, top, -2.2),
            HAZARD,
        );
    });
}

/// Adds the charging dock: a bench on four legs with a cradle for each of the two robots, a back
/// panel and a soft light under its shelf.
fn dock(draft: &mut Draft) {
    let top = HEIGHTS.1;
    for foot in BENCH {
        draft.leg(foot, top, 0.035, DARK);
    }
    draft.deck(
        Vec3::new(-1.6, top, -1.85),
        Vec3::new(1.5, top + 0.07, -1.15),
        TRIM,
    );
    let bed = top + 0.07;
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(-1.6, bed, -1.85),
            Vec3::new(1.5, 1.7, -1.78),
            TRIM,
        );
        for x in [-1.4, 0.2] {
            let pad = Vec3::new(x, bed, -1.72);
            soup.slab(pad, pad + Vec3::new(0.7, 0.06, 0.5), PANEL);
        }
    });
    draft.light(
        Glow::Dock,
        Vec3::new(-1.5, 1.6, -1.78),
        Vec3::new(1.4, 1.64, -1.74),
    );
    draft.lamp(Glow::Dock, Vec3::new(0.0, 1.5, -1.3));
}

/// Draws the station at its spot.
pub fn build(draft: &mut Draft) {
    draft.stand(STATION, &POSTS, 0.0);
    shelter(draft);
    dock(draft);
}
