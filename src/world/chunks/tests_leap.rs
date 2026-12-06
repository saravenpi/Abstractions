//! A leap of the focus, as a respawn or a teleport makes one: from a settled spot to another far
//! away, on foot, with the budget of play. On no frame is a vertex near the spot it reached drawn above
//! the shape its level rests at: no node and no detail chunk there eases down from a coarser level.

use std::time::{Duration, Instant};

use bevy::math::{DQuat, DVec3};
use bevy::mesh::MeshTag;
use bevy::prelude::*;

use super::budget::{Budget, COVERED, PLAY};
use super::morph::STEPS;
use super::reach::Reach;
use super::tests_fly::quiet;
use super::tests_fly::rig::rig;
use super::tests_reach::resize;
use super::tests_stream::idle;
use super::{Chunks, Sited};
use crate::space::Anchor;
use crate::world::ground::ATTRIBUTE_PARENT_POSITION;
use crate::world::{SpawnPoint, Terrain};

/// Radius in metres of the planet leapt on.
const RADIUS: f64 = 12_000.0;

/// Metres along the ground from the spawn to the spot the focus leaps to: far enough that the
/// quadtree holds only coarse nodes there before the leap.
const LEAP: f64 = 3000.0;

/// Metres over the ground the focus stands at, the eyes of a robot on foot.
const EYES: f64 = 2.0;

/// Metres around the focus whose vertices are watched.
const NEAR: f64 = 40.0;

/// Most metres a vertex may be drawn above the shape its level rests at.
const SLACK: f32 = 0.02;

/// Puts the focus of `app` on foot over the ground in the direction `up` from the planet centre and
/// returns where it stands.
fn stand(app: &mut App, up: DVec3) -> DVec3 {
    let globe = app.world().resource::<Terrain>().globe().clone();
    let ground = f64::from(globe.height(up).max(0.0));
    let at = up * (globe.radius() + ground + EYES);
    let anchor = *app.world().resource::<Anchor>();
    app.world_mut()
        .insert_resource(SpawnPoint(anchor.to_render(at)));
    at
}

/// Returns the most metres a vertex of `entity` within [`NEAR`] of `focus` is drawn above its own
/// shape at the factor its tag holds, or nothing for a mesh with no parent shape.
fn lift(world: &World, entity: Entity, focus: DVec3) -> Option<f32> {
    let factor = f64::from(world.get::<MeshTag>(entity)?.value) / f64::from(STEPS);
    let sited = world.get::<Sited>(entity)?;
    let handle = &world.get::<Mesh3d>(entity)?.0;
    let mesh = world.resource::<Assets<Mesh>>().get(handle)?;
    let own = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let parent = mesh.attribute(ATTRIBUTE_PARENT_POSITION)?.as_float3()?;
    let at = |p: &[f32; 3]| sited.pos + sited.rot * Vec3::from(*p).as_dvec3();
    let pairs = own.iter().zip(parent).map(|(a, b)| (at(a), at(b)));
    let near = pairs.filter(|(a, _)| a.distance(focus) < NEAR);
    near.map(|(a, b)| (a.lerp(b, factor).length() - a.length()) as f32)
        .reduce(f32::max)
}

/// Returns the most metres a vertex drawn near `focus` sits above the shape its level rests at.
fn rise(world: &World, focus: DVec3) -> f32 {
    let chunks = world.resource::<Chunks>();
    let nodes = chunks.nodes.live.values().filter(|n| n.visible);
    let shown = chunks.loaded.values().filter(|l| l.shown);
    let entities = nodes.map(|n| n.entity).chain(shown.map(|l| l.entity));
    entities
        .filter_map(|entity| lift(world, entity, focus))
        .fold(0.0, f32::max)
}

/// Runs frames until the streaming, every morph and the leap are at rest, and asserts after each
/// that nothing near `focus` is drawn above where it rests.
fn watch(app: &mut App, focus: Option<DVec3>) {
    let begun = Instant::now();
    for frame in 0.. {
        app.update();
        if let Some(focus) = focus {
            let rise = rise(app.world(), focus);
            assert!(
                rise <= SLACK,
                "frame {frame}: ground drawn {rise} m above where it rests"
            );
        }
        let chunks = app.world().resource::<Chunks>();
        if idle(app.world()) && quiet(chunks) && !chunks.motion.leapt {
            return;
        }
        assert!(begun.elapsed() < Duration::from_secs(300), "never settled");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A focus settled on foot leaps 3 km with the budget of play, as a respawn carries the robot home:
/// every node and detail chunk near the spot it reaches is drawn at the level it rests at from the
/// first frame, none eases down from the shape of a coarser one, and the leap is forgotten once the
/// ground there is at rest.
#[test]
fn a_leap_draws_no_ground_above_where_it_rests() {
    let mut app = rig();
    app.insert_resource(Reach::of(Some(4)))
        .insert_resource(Budget(COVERED));
    resize(&mut app, RADIUS);
    let anchor = *app.world().resource::<Anchor>();
    let up = anchor
        .to_frame(app.world().resource::<SpawnPoint>().0)
        .normalize();
    stand(&mut app, up);
    watch(&mut app, None);
    app.insert_resource(Budget(PLAY));
    let axis = up.any_orthonormal_vector();
    let focus = stand(&mut app, DQuat::from_axis_angle(axis, LEAP / RADIUS) * up);
    watch(&mut app, Some(focus));
    assert!(!app.world().resource::<Chunks>().motion.leapt);
}
