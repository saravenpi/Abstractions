//! Tests of settling: a thing over ground that is then dug ends on the floor of the hole, in the world
//! and in the ground that is saved, and a thing on ground no one dug, under the ground or too far
//! over it stays where it lies.

use std::sync::Arc;

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::rest::Under;
use super::settle::plugin;
use super::tests_round::worn_pack;
use super::tune::DROP;
use super::{Ground, Lies, Shed, lying, shed_stack};
use crate::craft::stage::earth;
use crate::space::{Anchor, Placed};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::Face;
use crate::world::vox::Recut;
use crate::world::{Globe, Solid, Terrain};

/// Where the hole of the tests is dug: a point of the 2 m grid of the finest mesh, in chart
/// coordinates.
const SPOT: Vec2 = Vec2::new(40.0, -18.0);

/// A place 30 m from the hole, on ground no one digs.
const AWAY: Vec2 = Vec2::new(70.0, -18.0);

/// Height of the middle of the things of the tests over their underside, in metres.
const RISE: f32 = 0.2;

/// Returns a view of a small planet, quick to sample, and the anchor of a robot standing at [`SPOT`].
fn land() -> (Terrain, Anchor) {
    let globe = Arc::new(Globe::new(9, 6000.0, 22.0));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let anchor = Anchor::surface(BodyId::default(), &terrain, Vec3::new(SPOT.x, 0.0, SPOT.y));
    (terrain, anchor)
}

/// Returns the crater 1.5 m deep and 6 m across dug at [`SPOT`] of `terrain`.
fn stamp(terrain: &Terrain) -> DigStamp {
    let dir = terrain.embed(SPOT.x, 0.0, SPOT.y).normalize_or(DVec3::Y);
    DigStamp {
        planet: BodyId::default(),
        dir: dir.to_array(),
        radius: 3.0,
        depth: 1.5,
    }
}

/// Returns the planet position `over` metres over the undug ground of `terrain` at chart place `at`.
fn over_ground(terrain: &Terrain, at: Vec2, over: f32) -> DVec3 {
    terrain.embed(at.x, terrain.mesh_height(at.x, at.y) + over, at.y)
}

/// A thing lying where a crater is then pressed drops straight down onto the floor of the crater,
/// and once there it is not moved again.
#[test]
fn a_thing_over_a_crater_rests_on_its_floor() {
    let (terrain, anchor) = land();
    let mut digs = Digs::default();
    digs.push(stamp(&terrain));
    let under = Under {
        terrain: &terrain,
        anchor: &anchor,
        digs: Some(&digs),
        lit: None,
    };
    let base = over_ground(&terrain, SPOT, 0.0);
    let to = under.rest(base, true).expect("the thing hangs over a hole");
    let floor = Solid::under(&terrain, &anchor, Some(&digs)).floor(Vec3::new(SPOT.x, 0.0, SPOT.y));
    let landed = terrain.locate(to);
    assert!((landed.y - floor).abs() < 0.01, "{} not {floor}", landed.y);
    assert!(landed.xz().distance(SPOT) < 0.01, "it slid to {landed}");
    assert!(terrain.locate(base).y - landed.y > 1.4);
    assert_eq!(under.rest(to, true), None);
}

/// A thing stays where it lies on ground no one dug, when no crater changed near it, under the ground
/// as in a cave, and when the floor is farther down than a thing drops.
#[test]
fn a_thing_with_no_dug_floor_in_reach_stays() {
    let (terrain, anchor) = land();
    let mut digs = Digs::default();
    digs.push(stamp(&terrain));
    let under = Under {
        terrain: &terrain,
        anchor: &anchor,
        digs: Some(&digs),
        lit: None,
    };
    assert_eq!(under.rest(over_ground(&terrain, AWAY, 0.0), true), None);
    assert_eq!(under.rest(over_ground(&terrain, AWAY, 1.0), true), None);
    assert_eq!(under.rest(over_ground(&terrain, SPOT, 0.0), false), None);
    assert_eq!(under.rest(over_ground(&terrain, SPOT, -4.5), true), None);
    assert_eq!(under.rest(over_ground(&terrain, SPOT, DROP), true), None);
    let bare = Under {
        digs: None,
        ..under
    };
    assert_eq!(bare.rest(over_ground(&terrain, SPOT, 0.0), true), None);
}

/// Returns an app that settles, with a heap drawn at [`SPOT`] and one at [`AWAY`], both on undug
/// ground and kept in the ground of a game alone, and the two of them.
fn app() -> (App, [Entity; 2]) {
    let (terrain, anchor) = land();
    let (mut pack, _) = worn_pack();
    let mut shed = Shed::default();
    shed_stack(&mut pack, &mut shed, 0, 1.0);
    let thing = shed.0.pop().expect("a heap");
    let mut ground = Ground::default();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_message::<Recut>();
    let drawn = [SPOT, AWAY].map(|at| {
        let base = over_ground(&terrain, at, 0.0);
        let record = lying(&thing, (BodyId::default(), base), &earth(), 0.0).expect("a record");
        ground.put(record, thing.clone(), &mut pack);
        let laid = ground.pile.lying.last().expect("the heap lies").clone();
        let rot = DQuat::from_rotation_arc(DVec3::Y, base.normalize());
        let pos = base + rot * DVec3::Y * f64::from(RISE);
        let lies = Lies {
            id: laid.id,
            mass: laid.mass,
            name: "bone",
            rise: RISE,
        };
        let placed = (Placed { pos, rot }, Transform::default());
        app.world_mut().spawn((lies, placed)).id()
    });
    app.insert_resource(terrain)
        .insert_resource(anchor)
        .insert_resource(ground)
        .init_resource::<Digs>()
        .add_plugins(plugin);
    (app, drawn)
}

/// Returns the height above sea level of the underside of thing `entity` of `app`, in metres, and the
/// height the ground kept for it.
fn heights(app: &App, entity: Entity) -> (f32, f32) {
    let world = app.world();
    let terrain = world.resource::<Terrain>();
    let (lies, placed) = (world.get::<Lies>(entity), world.get::<Placed>(entity));
    let (lies, placed) = lies.zip(placed).expect("the thing is drawn");
    let base = placed.pos - placed.rot * DVec3::Y * f64::from(lies.rise);
    let kept = world.resource::<Ground>().pile.get(lies.id);
    let kept = DVec3::from(kept.expect("the thing lies").at);
    (terrain.locate(base).y, terrain.locate(kept).y)
}

/// In the running game a heap lies still on undug ground; when a crater is pressed under it, it ends
/// on the floor of the crater, and the ground of the save keeps it there. The heap 30 m away never
/// moves.
#[test]
fn a_heap_drops_into_the_hole_dug_under_it_and_another_stays() {
    let (mut app, [near, far]) = app();
    app.update();
    let before = [near, far].map(|entity| heights(&app, entity));
    assert!((before[0].0 - before[0].1).abs() < 1e-3);
    let hole = stamp(app.world().resource::<Terrain>());
    app.world_mut().resource_mut::<Digs>().push(hole);
    app.update();
    app.update();
    let world = app.world();
    let (terrain, anchor) = (world.resource::<Terrain>(), world.resource::<Anchor>());
    let digs = world.resource::<Digs>();
    let floor = Solid::under(terrain, anchor, Some(digs)).floor(Vec3::new(SPOT.x, 0.0, SPOT.y));
    let (drawn, kept) = heights(&app, near);
    assert!(
        (drawn - floor).abs() < 0.01,
        "drawn at {drawn}, not {floor}"
    );
    assert!((kept - floor).abs() < 0.01, "kept at {kept}, not {floor}");
    assert!(before[0].0 - drawn > 1.4, "it dropped from {}", before[0].0);
    assert_eq!(heights(&app, far), before[1]);
}
