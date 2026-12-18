//! The mast west of the habitat: it carries the beacon that marks home from afar, the dish and the
//! aerials of the link, and a cabinet at its foot that is cabled to the habitat. Three guys hold it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::plinth;
use crate::home::block::Block;
use crate::home::cables;
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::habitat::{self, SOCKETS};
use crate::home::paint::{DARK, DECK, HATCH, TRIM};
use crate::home::soup::Soup;
use crate::home::tune::Spot;

/// Where the mast stands, east and south of the base centre.
const AT: Vec2 = Vec2::new(-23.5, 8.0);

/// Height in metres of the mast, of the ring its guys hold it by, and the distance of their anchors.
const HEIGHTS: (f32, f32, f32) = (8.5, 6.0, 2.8);

/// Where the cable to the habitat leaves the cabinet.
const PLUG: Vec3 = Vec3::new(0.75, 0.5, -0.35);

/// Adds a six-sided dish 0.38 m in radius centred on `centre`, open along `axis`, with its feed and
/// the strut that holds it from `foot`, and the box around the dish as its body.
fn dish(soup: &mut Soup, centre: Vec3, axis: Vec3, foot: Vec3) {
    let (radius, side) = (0.38, axis.any_orthonormal_vector());
    let rim = |i: u32| {
        let turn = Quat::from_axis_angle(axis, i as f32 * TAU / 6.0);
        centre + turn * side * radius
    };
    for i in 0..6 {
        let edge = [rim(i), rim(i + 1)];
        let out = (edge[0] + edge[1]) * 0.5 - centre - axis * radius;
        soup.facet([centre - axis * 0.16, edge[0], edge[1]], out, TRIM, false);
        soup.facet([centre - axis * 0.07, edge[0], edge[1]], axis, HATCH, false);
    }
    soup.beam(foot, centre - axis * 0.14, 0.03, DARK);
    soup.beam(centre - axis * 0.07, centre + axis * 0.22, 0.012, DARK);
    let reach = Vec3::splat(radius);
    soup.body(Block::between(centre - reach, centre + reach));
}

/// Adds the mast, its cross arm with two aerials, the dish and the cabinet at its foot.
fn tower(draft: &mut Draft) {
    let top = HEIGHTS.0;
    let aim = Vec3::new(0.5, 0.7, 0.5).normalize();
    draft.draw(|soup| {
        soup.beam(Vec3::ZERO, Vec3::Y * top, 0.09, DARK);
        soup.beam(
            Vec3::new(-0.7, 7.2, 0.0),
            Vec3::new(0.7, 7.2, 0.0),
            0.04,
            DARK,
        );
        for x in [-0.7, 0.7] {
            let lo = Vec3::new(x - 0.08, 6.9, -0.03);
            soup.slab(lo, lo + Vec3::new(0.16, 0.6, 0.06), HATCH);
        }
        dish(
            soup,
            Vec3::new(0.5, 5.2, 0.3),
            aim,
            Vec3::new(0.0, 5.0, 0.0),
        );
        soup.slab(Vec3::new(0.25, 0.0, -0.6), Vec3::new(0.75, 1.2, -0.1), TRIM);
    });
}

/// Adds the three guys from the ring of the mast down to their anchors in the ground.
fn guys(draft: &mut Draft) {
    for k in 0..3 {
        let out = Vec2::from_angle(k as f32 * TAU / 3.0 + 0.5) * HEIGHTS.2;
        let anchor = Vec3::new(out.x, draft.ground(out), out.y);
        draft.feet.push(draft.at(anchor));
        draft.draw(|soup| soup.beam(Vec3::Y * HEIGHTS.1, anchor, 0.015, DARK));
    }
}

/// Adds the beacon at the top of the mast, with the lamp it casts its light from.
fn beacon(draft: &mut Draft) {
    let (top, half) = (HEIGHTS.0, 0.13);
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(-half, top - 0.08, -half),
            Vec3::new(half, top, half),
            TRIM,
        );
    });
    draft.light(
        Glow::Beacon,
        Vec3::new(-half, top, -half),
        Vec3::new(half, top + 0.26, half),
    );
    draft.lamp(Glow::Beacon, Vec3::Y * (top + 0.13));
}

/// Returns the base-frame position of the top of the comms mast on `lot`.
pub fn top(lot: &crate::home::lot::Lot) -> Vec3 {
    let corners =
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec2::new(x, z) * 0.9);
    lot.stand(Spot { at: AT, yaw: 0.0 }, &corners, super::SET.0)
        .transform_point3(Vec3::Y * HEIGHTS.0)
}

/// Draws the mast on its plinth, and the cables from its cabinet to the west wall of the habitat.
pub fn build(draft: &mut Draft) {
    plinth(draft, Spot { at: AT, yaw: 0.0 }, Vec2::splat(0.9), DECK);
    tower(draft);
    guys(draft);
    beacon(draft);
    let plug = draft.at(PLUG);
    let socket = habitat::pose(draft.lot).transform_point3(SOCKETS[1]);
    cables::build(draft, plug, socket);
}
