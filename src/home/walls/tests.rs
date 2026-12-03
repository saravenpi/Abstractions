//! Tests of the habitat as a solid shell: what flies at a wall stops at it, the open doorway lets it
//! through, what falls inside stops on the floor, and the render box is the box the base calls
//! indoors, where no weather is drawn.

use bevy::math::DQuat;
use bevy::prelude::*;

use super::super::habitat::{DOOR, DOORWAY, SIZE, THICK};
use super::super::tests::base;
use super::cross::{INNER, OUTER};
use super::{HALL, Walls};
use crate::space::{Anchor, Frame};

/// The habitat at the render origin, its axes the render axes, its door slid `open` of its way.
fn house(open: f32) -> Walls {
    Walls {
        origin: Vec3::ZERO,
        turn: Quat::IDENTITY,
        open,
    }
}

/// A move from outside into the front wall beside the doorway stops on its outer face, its normal
/// pointing back out; the same move into the shut doorway stops on the leaf side too, and into the
/// open doorway it passes.
#[test]
fn a_move_from_outside_stops_on_the_wall() {
    let front = SIZE.z * 0.5;
    let beside = Vec3::new(-3.0, 1.0, front + 0.3);
    let (hit, normal) = house(0.0)
        .stop(beside, beside - Vec3::Z * 0.6)
        .expect("the wall stops it");
    assert!(
        (hit.z - front).abs() < 1e-4 && normal == Vec3::Z,
        "{hit} {normal}"
    );
    let door = Vec3::new(DOOR.x, 1.0, front + 0.3);
    let into = door - Vec3::Z * 0.6;
    assert!(
        house(0.0).stop(door, into).is_some(),
        "a shut door stops it"
    );
    assert!(
        house(1.0).stop(door, into).is_none(),
        "an open door lets it in"
    );
}

/// A move from inside toward the back wall stops on its inner face, one down through the floor stops
/// on the floor with its normal up, and one that stays in the room meets nothing.
#[test]
fn a_move_from_inside_stops_on_the_walls_and_the_floor() {
    let walls = house(0.0);
    let back = Vec3::new(0.0, 1.0, INNER.lo.z + 0.2);
    let (hit, normal) = walls.stop(back, back - Vec3::Z).expect("the back wall");
    assert!((hit.z - INNER.lo.z).abs() < 1e-4 && normal == Vec3::Z);
    let low = Vec3::new(0.5, 0.1, 0.0);
    let (hit, normal) = walls.stop(low, low - Vec3::Y * 0.5).expect("the floor");
    assert!(hit.y.abs() < 1e-4 && normal == Vec3::Y, "{hit} {normal}");
    assert!(walls.stop(low, low + Vec3::X).is_none());
}

/// Many short moves aimed at the house from every side, as a thrown fleck steps through a frame,
/// never end inside it while the door is shut, and a move far from the house is not read at all.
#[test]
fn nothing_thrown_from_outside_ends_inside() {
    let walls = house(0.0);
    for k in 0..72 {
        let bearing = k as f32 * 5.0_f32.to_radians();
        let mut at = Vec3::new(
            bearing.cos() * 12.0,
            1.2 + (k % 5) as f32 * 0.4,
            bearing.sin() * 12.0,
        );
        let step = -at.with_y(0.0).normalize() * 0.4;
        for _ in 0..60 {
            let to = at + step;
            match walls.stop(at, to) {
                Some((hit, normal)) => at = hit + normal * 0.01,
                None => at = to,
            }
            assert!(!INNER.holds(at), "bearing {k}: {at} is inside");
        }
    }
    assert!(walls.stop(Vec3::X * 40.0, Vec3::X * 39.0).is_none());
}

/// Points of the habitat in its own axes that are indoors: in the hall, in a far corner under the
/// ceiling, and in the roof.
const INDOORS: [Vec3; 3] = [
    Vec3::new(0.5, 1.5, 0.0),
    Vec3::new(-6.0, 2.7, -3.9),
    Vec3::new(6.0, SIZE.y + THICK.3 * 0.5, 3.9),
];

/// Points of the habitat in its own axes that are not: on the porch, over the roof and beside a wall.
const OUTDOORS: [Vec3; 3] = [
    Vec3::new(DOOR.x, 1.0, SIZE.z * 0.5 + 0.6),
    Vec3::new(0.0, OUTER.hi.y + 0.2, 0.0),
    Vec3::new(SIZE.x * 0.5 + 0.3, 1.0, 0.0),
];

/// The render box of the habitat is the box the base calls indoors, where the weather particles are
/// not drawn: every point of the rooms and under the roof is in it, the porch, the roof top and the
/// air round the walls are not.
#[test]
fn the_render_box_is_the_indoors_of_the_base() {
    for seed in [1, 7, 42] {
        let (base, _) = base(seed);
        let anchor = Anchor {
            frame: Frame::Surface(base.body),
            origin: base.door,
            rotation: DQuat::IDENTITY,
            flat: false,
        };
        let walls = base
            .walls(&anchor, None)
            .expect("on the planet of the base");
        let to_render = |local: Vec3| walls.origin + walls.turn * local;
        for (local, inside) in INDOORS
            .iter()
            .map(|p| (p, true))
            .chain(OUTDOORS.iter().map(|p| (p, false)))
        {
            let at = to_render(*local);
            assert_eq!(walls.inside(at), inside, "seed {seed}: {local}");
            assert_eq!(base.shelters(&anchor, at), inside, "seed {seed}: {local}");
        }
    }
}

/// The hall is the room between the two inner walls, the size the audio rings: about 5.6 by 2.8 by
/// 8.5 metres, and its door is in the doorway.
#[test]
fn the_hall_and_the_door_are_where_the_house_has_them() {
    assert!((HALL - Vec3::new(5.6, 2.8, 8.5)).length() < 1e-4, "{HALL}");
    let (door, out) = house(0.0).door();
    assert!(door == DOOR && out == Vec3::Z && DOORWAY.x > 1.0);
}
