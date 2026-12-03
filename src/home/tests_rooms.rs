//! Tests of the inside of the habitat: a body stands on its floor in every room, the rooms are where
//! the base says they are, the ramp reaches the ground, and two machines draw the same house.

use bevy::prelude::*;

use super::block::Block;
use super::fixture::Fixture;
use super::habitat::{self, DOOR, SIZE, THICK};
use super::plan::{draw, plan};
use super::spawn::solid;
use super::stage::{BALL, dropped, stage};
use super::tests::base;
use super::tune::{HABITAT, HABITAT_GROUND, HABITAT_RELIEF, REPAIR};

/// A place to stand in each room, right and back of the centre of the habitat: in the workshop
/// bay, in the hall and in the cradle of the repair station.
const ROOMS: [(&str, Vec2); 3] = [
    ("workshop", Vec2::new(-4.6, 0.6)),
    ("hall", Vec2::new(0.6, 0.2)),
    ("repair", Vec2::new(5.2, -1.8)),
];

/// A body dropped in each room comes to rest on the floor, at the height of the door step, and is
/// still there after five seconds: it does not fall through and nothing pushes it.
#[test]
fn a_body_stands_on_the_floor_of_every_room() {
    for seed in [1, 7, 42] {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let pose = habitat::pose(&lot);
        let mut app = stage(solid(&draw(&lot).blocks));
        for (room, at) in ROOMS {
            let floor = pose.transform_point3(Vec3::new(at.x, 0.0, at.y));
            let (end, speed) = dropped(&mut app, floor + Vec3::Y * 1.2);
            let off = end - floor - Vec3::Y * BALL;
            assert!(
                off.length() < 0.05 && speed < 0.05,
                "seed {seed}: in the {room} the body is {off} from the floor at {speed} m/s"
            );
        }
    }
}

/// The base knows its rooms: every place to stand is indoors, the roof, the landing and the wake
/// point are not, the cradle is the one place the repair station reaches, and the workbench and the
/// repair station the robot aims at stand indoors.
#[test]
fn the_base_knows_its_rooms() {
    for seed in 1..=12 {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let pose = habitat::pose(&lot);
        let planet = |p: Vec3| lot.planet(pose.transform_point3(p));
        for (room, at) in ROOMS {
            let stood = planet(Vec3::new(at.x, 0.9, at.y));
            assert!(base.indoors(stood), "seed {seed}: {room} is not indoors");
            assert_eq!(
                base.at_repair(stood),
                room == "repair",
                "seed {seed}: {room}"
            );
        }
        for fitting in habitat::fittings() {
            let middle = planet((fitting.aim.0 + fitting.aim.1) * 0.5);
            assert!(
                base.indoors(middle),
                "seed {seed}: {:?} is outside",
                fitting.kind
            );
        }
        let roof = SIZE.y + THICK.3 + 0.5;
        assert!(!base.indoors(planet(Vec3::new(0.0, roof, 0.0))));
        assert!(!base.indoors(planet(Vec3::new(DOOR.x, 0.9, SIZE.z * 0.5 + 0.8))));
        assert!(!base.indoors(base.wake) && !base.at_repair(base.wake));
        assert!(!base.at_repair(planet(Vec3::new(5.2, roof + 1.0, -1.8))));
        assert!(!base.at_repair(base.centre) && !base.at_repair(base.pad));
    }
}

/// The points other areas read stand where the habitat is drawn: the cradle of the tuning file is
/// that of the rooms, the panel of the repair station stands a step from the robot in the cradle,
/// outside the box the robot stands in, and the workbench is a step from the middle of its bay.
#[test]
fn the_named_points_are_those_of_the_rooms() {
    let cradle = HABITAT.point(habitat::CRADLE);
    assert!(cradle.distance(REPAIR.0) < 1e-4, "{cradle}");
    let [bench, station] = habitat::fittings();
    assert_eq!(
        (bench.kind, station.kind),
        (Fixture::Workshop, Fixture::Cradle)
    );
    let gap = |(lo, hi): (Vec3, Vec3), at: Vec3| (at.clamp(lo, hi) - at).length();
    let stood = Vec3::new(habitat::CRADLE.x, 0.9, habitat::CRADLE.y);
    let apart = gap(station.aim, stood);
    assert!(apart > 0.5 && apart < 1.6, "{apart}");
    let apart = gap(bench.aim, Vec3::new(-5.2, 0.9, 0.0));
    assert!(apart > 0.0 && apart < 1.0, "{apart}");
}

/// Returns true when `block` is the ramp: the one box 0.12 m thick and 2 m wide.
fn is_ramp(block: &&Block) -> bool {
    (block.size.x - 0.12).abs() < 1e-4 && (block.size.z - 2.0).abs() < 1e-4
}

/// On 20 seeds the ramp starts at the landing, level with the floor, ends in the ground and is no
/// steeper than 35 degrees, which the robot walks.
#[test]
fn the_ramp_reaches_the_ground_at_a_walkable_slope() {
    for seed in 1..=20 {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let pose = habitat::pose(&lot);
        let draft = draw(&lot);
        let ramp = draft.blocks.iter().find(is_ramp).expect("a ramp");
        let along = ramp.rot * Vec3::Y * ramp.size.y * 0.5;
        let (a, b) = (ramp.at - along, ramp.at + along);
        let (top, foot) = if a.y > b.y { (a, b) } else { (b, a) };
        let step = pose.inverse().transform_point3(top).y;
        assert!((-0.2..0.05).contains(&step), "seed {seed}: step {step}");
        let buried = lot.ground(foot.x, foot.z) - foot.y;
        assert!((0.0..0.3).contains(&buried), "seed {seed}: foot {buried}");
        let slope = ((top.y - foot.y) / (top - foot).length()).asin();
        let degrees = slope.to_degrees();
        assert!(degrees < 35.0, "seed {seed}: the ramp climbs {degrees}");
    }
}

/// Two machines with the same world draw the same base: the same solid boxes, the same lamps and the
/// same hinge of the door, so a door that one player opens is the same door for the other. A world
/// that is loaded again is drawn from its seed the same way.
#[test]
fn two_machines_draw_the_same_base() {
    for seed in [1, 42] {
        let (here, there) = (base(seed), base(seed));
        assert_eq!(here.0, there.0);
        let (mine, theirs) = (plan(&here.0.lot(&here.1)), plan(&there.0.lot(&there.1)));
        assert_eq!(mine.blocks, theirs.blocks);
        assert_eq!(mine.lamps, theirs.lamps);
        assert_eq!(mine.hinge, theirs.hinge);
        let leaf = here.0.lot(&here.1).planet(mine.hinge.shut);
        let apart = leaf.distance(here.0.door);
        assert!(apart < 1.5, "seed {seed}: the leaf hangs {apart} m off");
    }
}

/// Returns the difference in metres between the highest and the lowest ground on rings of the disc
/// under the habitat, its porch and its ramp, in the world of `seed`.
fn habitat_relief(seed: u64) -> f32 {
    let (base, globe) = base(seed);
    let lot = base.lot(&globe);
    let (centre, reach) = HABITAT_GROUND;
    let rings = [0.0, 0.35, 0.7, 1.0].map(|share| share * reach);
    let around = (0..16).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_8));
    let spots = around.flat_map(|dir| rings.map(|ring| centre + dir * ring));
    let heights: Vec<f32> = spots.map(|p| lot.ground(p.x, p.y)).collect();
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    heights.iter().copied().fold(f32::MIN, f32::max) - low
}

/// The habitat stands on ground that is close to flat, so its floor is a short ramp above the
/// ground: within the limit on nearly every seed, and never beyond twice the limit.
#[test]
fn habitat_ground_is_close_to_flat() {
    let reliefs: Vec<f32> = (1..=20).map(habitat_relief).collect();
    let worst = reliefs.iter().copied().fold(0.0, f32::max);
    assert!(
        worst < HABITAT_RELIEF * 2.0 + 0.4,
        "habitat relief {worst} m"
    );
    let gentle = reliefs
        .iter()
        .filter(|r| **r < HABITAT_RELIEF + 0.4)
        .count();
    assert!(
        gentle >= 18,
        "only {gentle} of 20 habitats within the limit"
    );
}
