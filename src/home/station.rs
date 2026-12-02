//! The home station: the service canopy beside the landing pad. Under its roof of solar cells stand
//! the charging dock of the robots, a tool cabinet, a hose reel for the tanks and a crate.

#[cfg(test)]
use bevy::math::Affine3A;
use bevy::prelude::*;

use super::draft::Draft;
use super::glow::Glow;
#[cfg(test)]
use super::lot::Lot;
use super::paint::{CRATE, DARK, HATCH, HAZARD, HULL, PANEL, SOLAR, TRIM};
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

/// Centre of the storage crate and the length of its sides, in metres.
const BOX: (Vec2, f32) = (Vec2::new(-2.0, 0.9), 0.8);

/// Centre of the tool cabinet, right and back of the centre of the station.
const CABINET: Vec2 = Vec2::new(2.1, -1.5);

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

/// Returns the height of the highest ground under the square of half side `half` around `centre`.
fn bed(draft: &Draft, centre: Vec2, half: f32) -> f32 {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| draft.ground(centre + Vec2::new(x, z) * half))
        .into_iter()
        .fold(f32::MIN, f32::max)
}

/// Adds the storage crate on four stubs with a case on top.
fn stores(draft: &mut Draft) {
    let (centre, half) = (BOX.0, BOX.1 * 0.5);
    let floor = bed(draft, centre, half) + 0.06;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        draft.leg(
            centre + Vec2::new(x, z) * (half - 0.07),
            floor + 0.02,
            0.05,
            DARK,
        );
    }
    let (lo, hi) = (centre - Vec2::splat(half), centre + Vec2::splat(half));
    let lid = floor + BOX.1;
    draft.deck(lo.extend(floor).xzy(), hi.extend(lid).xzy(), CRATE);
    draft.deck(
        Vec3::new(lo.x + 0.1, lid, lo.y + 0.15),
        Vec3::new(lo.x + 0.6, lid + 0.35, lo.y + 0.6),
        HATCH,
    );
}

/// Adds the tool cabinet, set into the ground, with the hose reel on its side.
fn cabinet(draft: &mut Draft) {
    let low = bed(draft, CABINET, 0.45) - 0.3;
    draft.deck(
        Vec3::new(CABINET.x - 0.45, low, CABINET.y - 0.3),
        Vec3::new(CABINET.x + 0.45, low + 2.0, CABINET.y + 0.3),
        TRIM,
    );
    let reel = Vec3::new(CABINET.x, low + 1.3, CABINET.y + 0.3);
    draft.draw(|soup| {
        soup.slab(
            reel - Vec3::splat(0.2),
            reel + Vec3::new(0.2, 0.2, 0.12),
            DARK,
        )
    });
}

/// Draws the station at its spot.
pub fn build(draft: &mut Draft) {
    draft.stand(STATION, &POSTS, 0.0);
    shelter(draft);
    dock(draft);
    stores(draft);
    cabinet(draft);
}
