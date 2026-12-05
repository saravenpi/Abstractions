//! Tests of the ring of dust of a stomp: every vertex of the ring sits on the ground under it, the
//! floor of the chamber in a cave, the ring strikes only a robot on the ground where it passes, less
//! the farther out, and an animal stomps only where its ring will reach.

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};
use bevy::mesh::VertexAttributeValues::Float32x3;
use bevy::prelude::*;

use super::boss_arc::range;
use super::boss_foe::pick_special;
use super::boss_fx::plane;
use super::boss_mind::BossSpecial;
use super::tune::{
    CHARGE_FAR, WAVE_HIGH, WAVE_LEFT, WAVE_LIFT, WAVE_REACH, WAVE_SIDES, WAVE_WIDTH,
};
use super::wave::{PROFILE, RINGS, Wave, lay, left, mesh, passes, vertex};
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::place::Spot;
use crate::fauna::rig::planet;
use crate::player::{BODY_LENGTH, BODY_RADIUS};
use crate::world::Terrain;
use crate::world::globe::Face;

/// Returns a wave `radius` metres out from `centre` in the frame `spot`, which dies 40 m out.
fn wave(spot: Spot, centre: Vec2, radius: f32) -> Wave {
    Wave {
        spot,
        centre,
        radius,
        reach: 40.0,
        struck: false,
    }
}

/// Returns the height of a made-up ground that slopes and rolls, over `(x, z)`.
fn hills(at: Vec2) -> f32 {
    0.3 * at.x + 1.5 * (0.4 * at.y).sin()
}

/// Returns the height over the ground under it at which the vertices of ring `ring` of a wave lie.
const LIFT: fn(usize) -> f32 = |ring| WAVE_LIFT + PROFILE[ring].1 * WAVE_HIGH;

/// All the way round, each vertex of every ring sits on the ground under it: its feet on it, its
/// shoulders and its crest the height of the rounded ridge over it, the crest highest and the most
/// opaque, the feet clear. On a slope the ring is not flat.
#[test]
fn every_ring_vertex_sits_on_the_ground_under_it() {
    let spot = Spot::at(DVec3::Y, 6.0e6);
    let wave = wave(spot, Vec2::new(3.0, -2.0), 9.0);
    let crest = PROFILE.iter().map(|p| p.1).fold(0.0, f32::max);
    assert_eq!(crest, PROFILE[RINGS / 2].1);
    assert!(PROFILE[0].2 == 0.0 && PROFILE[RINGS - 1].2 == 0.0 && PROFILE[RINGS / 2].2 == 1.0);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for (ring, row) in PROFILE.iter().enumerate() {
        for side in 0..WAVE_SIDES {
            let at = vertex(&wave, (ring, side), &hills);
            let over = at.y - hills(at.xz());
            assert!((over - LIFT(ring)).abs() < 1e-4, "ring {ring} side {side}");
            let out = at.xz().distance(wave.centre);
            let want = wave.radius + row.0 * WAVE_WIDTH;
            assert!((out - want).abs() < 1e-3, "ring {ring} is {out} m out");
            (low, high) = (low.min(at.y), high.max(at.y));
        }
    }
    assert!(high - low > 3.0, "the ring lies flat on a slope");
}

/// The mesh of a wave is laid on the ground of the planet: each vertex written into it is at the
/// drawn ground height under it, on the real terrain of the rig.
#[test]
fn the_mesh_of_a_wave_is_laid_on_the_terrain() {
    let (_, globe, _) = planet(false);
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let spot = Spot::at(DVec3::Y, globe.radius());
    let wave = wave(spot, Vec2::new(12.0, 5.0), 18.0);
    let ground = |at: Vec2| spot.ground(&terrain, at);
    let mut laid = mesh();
    lay(&mut laid, &wave, &ground);
    let Some(Float32x3(points)) = laid.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("the mesh of the wave has no positions");
    };
    assert_eq!(points.len(), RINGS * WAVE_SIDES);
    for (i, point) in points.iter().enumerate() {
        let at = Vec3::from_array(*point);
        let over = at.y - spot.ground(&terrain, at.xz());
        let want = LIFT(i / WAVE_SIDES);
        assert!((over - want).abs() < 2e-3, "vertex {i} is {over} m up");
    }
}

/// The wave strikes a robot standing where its ring passes, and neither one a metre past the ring, nor
/// one the ring already left behind, nor one whose soles are over its crest.
#[test]
fn a_wave_strikes_only_where_its_ring_passes_on_the_ground() {
    let spot = Spot::at(DVec3::Y, 6.0e6);
    let (was, now) = (9.4, 10.0);
    let wave = wave(spot, Vec2::ZERO, now);
    let stands = 0.5 * BODY_LENGTH + BODY_RADIUS;
    let at = |out: f32, soles: f32| Vec3::new(out, soles + stands, 0.0);
    assert!(passes(&wave, was, at(now, 0.0), 0.0), "missed on the crest");
    let past = now + WAVE_WIDTH + BODY_RADIUS + 1.0;
    assert!(!passes(&wave, was, at(past, 0.0), 0.0), "struck ahead");
    let behind = was - WAVE_WIDTH - BODY_RADIUS - 1.0;
    assert!(!passes(&wave, was, at(behind, 0.0), 0.0), "struck behind");
    let jumped = at(now, WAVE_HIGH + 0.1);
    assert!(!passes(&wave, was, jumped, 0.0), "struck in the air");
    assert!(passes(&wave, was, at(now, 4.0), 4.0), "missed on a hill");
}

/// The largest animal stomps only when the ring will get to the robot, so the ring it raises is one
/// the player can meet: past it the animal charges, past a run it spits, and past the range of its
/// spit it starts nothing. A body that cannot make the attack that fits makes the next that does.
#[test]
fn an_animal_stomps_only_within_the_reach_of_its_ring() {
    let length = 14.0;
    let edge = WAVE_REACH * length;
    let any = |_: BossSpecial| true;
    assert_eq!(
        pick_special(edge - 0.5, length, any),
        Some(BossSpecial::Stomp)
    );
    assert_eq!(
        pick_special(edge + 0.5, length, any),
        Some(BossSpecial::Charge)
    );
    let run = CHARGE_FAR + length;
    assert_eq!(
        pick_special(run + 1.0, length, any),
        Some(BossSpecial::Spit)
    );
    assert_eq!(pick_special(range(length) + 1.0, length, any), None);
    let legless = |special: BossSpecial| special == BossSpecial::Spit;
    assert_eq!(
        pick_special(edge - 0.5, length, legless),
        Some(BossSpecial::Spit)
    );
    assert_eq!(pick_special(edge - 0.5, length, |_| false), None);
}

/// The shake of a stomp is whole at the feet and falls evenly to its least where the ring dies.
#[test]
fn the_shake_of_a_stomp_fades_as_its_ring_runs_out() {
    let spot = Spot::at(DVec3::Y, 6.0e6);
    let at = |radius: f32| left(&wave(spot, Vec2::ZERO, radius));
    assert!((at(0.0) - 1.0).abs() < 1e-6);
    assert!((at(40.0) - WAVE_LEFT).abs() < 1e-6);
    assert!(at(10.0) > at(30.0) && at(30.0) > at(40.0));
    assert!((at(80.0) - WAVE_LEFT).abs() < 1e-6, "past its reach");
}

/// In a cave every vertex of the ring lies on the floor of the chamber, tilted as it is, and not on
/// the hill over it; the plane a stomp there is sent with is that floor.
#[test]
fn in_a_cave_the_ring_lies_on_the_chamber_floor() {
    let spot = Spot::at(DVec3::Y, 6.0e6);
    let cave = CaveBound {
        floor_y: -30.0,
        tilt: Vec2::new(0.2, -0.1),
        center: Vec2::new(2.0, 1.0),
        radius: 25.0,
        height: 12.0,
    };
    let wave = wave(spot, Vec2::new(4.0, -3.0), 8.0);
    let ground = |at: Vec2| floor_or(Some(&cave), at, hills);
    for ring in 0..RINGS {
        for side in 0..WAVE_SIDES {
            let at = vertex(&wave, (ring, side), &ground);
            let over = at.y - cave.floor(at.xz());
            assert!(
                (over - LIFT(ring)).abs() < 1e-4,
                "ring {ring} side {side} is {over} m up"
            );
        }
    }
    let (point, up) = plane(&cave);
    assert!((up.length() - 1.0).abs() < 1e-5 && up.y > 0.9);
    for probe in [Vec2::ZERO, Vec2::new(7.0, -4.0), Vec2::new(-5.0, 9.0)] {
        let on = Vec3::new(probe.x, cave.floor(probe), probe.y);
        assert!(
            (on - point).dot(up).abs() < 1e-4,
            "{probe} is off the plane"
        );
    }
}
