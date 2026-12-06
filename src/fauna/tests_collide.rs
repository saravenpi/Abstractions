//! Tests of creature collisions against solid obstacles, each other and robots.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::math::{DVec3, Vec2, Vec3};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::Kind;
use super::attack::Drawn;
use super::beast::Beast;
use super::bulk::capsule;
use super::collide::actor::Actor;
use super::collide::math::{depenetrate_offset, push_from_robot};
use super::collide::pair::separate_pair;
use super::collide::resolve;
use super::fade::Fade;
use super::motion::Motion;
use super::place::Spot;
use super::react::{Mood, Temper};
use super::rig::planet;
use super::senses::Wits;
use super::want::Lead;
use crate::life::Life;
use crate::life::body::{Locomotion, frames};
use crate::player::{BODY_RADIUS, Player};
use crate::space::{Anchor, Location, Travel};
use crate::world::dither::Way;
use crate::world::globe::Face;
use crate::world::{GROUND, Terrain};

/// Finds the first drawn walking species index in `life`.
fn walker_index(life: &Life) -> usize {
    life.species
        .iter()
        .position(|s| s.body.locomotion == Locomotion::Walk)
        .expect("living planet has a walking species")
}

/// Spawns a bare `Beast` in `app` stepping in `spot` with local `pos` and `vel`.
pub(super) fn spawn_walker(
    app: &mut App,
    spot: Spot,
    life: &Life,
    species: usize,
    (pos, vel): (Vec3, Vec3),
) -> Entity {
    let spec = &life.species[species];
    let mut motion = Motion::new(&spec.body, pos, Vec3::X, 11);
    motion.root.vel.at = vel;
    let beast = Beast {
        lead: Lead::Herd { id: 1, slot: 0 },
        index: species as u16,
        spot,
        motion,
        parts: Vec::new(),
        mood: Mood::default(),
        temper: Temper::of(spec),
        wits: Wits::of(spec),
        fade: Fade::new(Way::In, 0.0),
        cave: None,
    };
    app.world_mut().spawn(beast).id()
}

/// Spawns a static wall box and a static terrain trimesh on the ground layer in `app`, and steps
/// once to index them.
fn add_solids(app: &mut App, spot: Spot, base_y: f32) {
    let anchor = *app.world().resource::<Anchor>();
    let rot = anchor.rotation_to_render(spot.rot);
    let wall_pos = anchor.to_render(spot.planet(Vec3::new(3.0, base_y + 2.0, 0.0)));
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(2.0, 4.0, 10.0),
        Transform::from_translation(wall_pos).with_rotation(rot),
    ));
    let tri_pos = anchor.to_render(spot.planet(Vec3::new(-8.0, base_y + 1.0, 0.0)));
    let floor = Collider::trimesh(
        vec![Vec3::ZERO, Vec3::X * 2.0, Vec3::Z * 2.0],
        vec![[0, 1, 2]],
    );
    app.world_mut().spawn((
        RigidBody::Static,
        floor,
        CollisionLayers::new(GROUND, LayerMask::ALL),
        Transform::from_translation(tri_pos).with_rotation(rot),
    ));
    (0..3).for_each(|_| app.update());
}

/// Builds a minimal physics app on a real planet for running `collide::resolve`.
pub(super) fn physics_app() -> (App, Terrain, Spot, Life, usize) {
    let (body, globe, life) = planet(true);
    let life = life.expect("living planet");
    let idx = walker_index(&life);
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let spot = Spot::at(DVec3::Y, globe.radius());
    let base_y = spot.ground(&terrain, Vec2::ZERO);
    let anchor = Anchor::surface(body, &terrain, Vec3::new(0.0, base_y, 0.0));
    let step = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .add_plugins(PhysicsPlugins::default())
        .init_asset::<Mesh>()
        .insert_resource(step)
        .insert_resource(terrain.clone())
        .insert_resource(anchor)
        .insert_resource(Location {
            body,
            travel: Travel::OnFoot,
        })
        .add_systems(Update, resolve);
    app.finish();
    app.cleanup();
    let robot = anchor.to_render(spot.planet(Vec3::new(0.0, base_y, 20.0)));
    app.world_mut()
        .spawn((Player, Transform::from_translation(robot)));
    add_solids(&mut app, spot, base_y);
    (app, terrain, spot, life, idx)
}

/// Non-aloft creatures slide along static wall colliders, ignore the trimesh of the ground and
/// escape overlap.
#[test]
fn walkers_slide_along_solids_and_escape_overlap() {
    let (mut app, terrain, spot, life, idx) = physics_app();
    let base_y = spot.ground(&terrain, Vec2::ZERO);
    let body = &life.species[idx].body;
    let edge = 2.0 - capsule(body.length, body.height).0.max(0.2);
    let slide_at = (
        Vec3::new(edge + 0.05, base_y, -3.0),
        Vec3::new(6.0, 0.0, 3.0),
    );
    let slider = spawn_walker(&mut app, spot, &life, idx, slide_at);
    let embedded = spawn_walker(
        &mut app,
        spot,
        &life,
        idx,
        (Vec3::new(2.3, base_y, 3.0), Vec3::ZERO),
    );
    let near_tri = spawn_walker(
        &mut app,
        spot,
        &life,
        idx,
        (Vec3::new(-7.5, base_y, 0.5), Vec3::ZERO),
    );
    app.update();
    let bs = app.world().get::<Beast>(slider).unwrap();
    assert!(
        bs.motion.root.at.x <= edge + 1e-2,
        "x={}",
        bs.motion.root.at.x
    );
    assert!(bs.motion.root.vel.at.x <= 1e-3 && bs.motion.root.vel.at.z > 2.5);
    let be = app.world().get::<Beast>(embedded).unwrap();
    assert!(
        be.motion.root.at.x <= edge + 1e-2,
        "unstuck={}",
        be.motion.root.at.x
    );
    let bt = app.world().get::<Beast>(near_tri).unwrap();
    assert!((bt.motion.root.at.x - (-7.5)).abs() < 1e-3);
    assert!(depenetrate_offset(Vec3::ZERO, Vec3::new(-0.3, 0.0, 0.0), true, 0.4, Vec2::X).x < -0.6);
}

/// Returns an animal for the separation pass at `at` in the frame `spot`, whose capsule of radius
/// `rad` runs `half` metres each way from there along the x of the frame, standing 1.5 m tall, with
/// no tail.
pub(super) fn actor(spot: Spot, at: Vec3, (half, rad): (f32, f32), mass: f32) -> Actor {
    let r = spot.planet(at).length();
    Actor {
        entity: Entity::from_raw_u32(1).unwrap(),
        species: 0,
        shift: Vec2::ZERO,
        pos: spot.planet(at),
        nose: spot.planet(at + Vec3::X * half),
        tail: spot.planet(at - Vec3::X * half),
        rad,
        lash: None,
        lash_rad: 0.0,
        r_min: r,
        r_max: r + 1.5,
        mass,
        spot,
    }
}

/// Pairwise separation weights pushes by inverse mass, lets flyers pass overhead unblocked, and
/// meets a long body along its drawn length: two long bodies side by side do not push each other,
/// where one standing in the flank of the other does.
#[test]
fn overlapping_beasts_separate_by_mass_while_flyers_clear_walkers() {
    let (_, globe, _) = planet(true);
    let spot = Spot::at(DVec3::Y, globe.radius());
    let light = actor(spot, Vec3::ZERO, (0.0, 1.0), 50.0);
    let heavy = actor(spot, Vec3::new(1.0, 0.0, 0.0), (0.0, 1.0), 450.0);
    let (pa, pb) = separate_pair(&light, &heavy).expect("overlapping ground pair");
    assert!(pa.x < 0.0 && pb.x > 0.0);
    assert!((pa.length() / pb.length() - 9.0).abs() < 1e-3);
    let flyer = actor(spot, Vec3::new(0.5, 3.5, 0.0), (0.0, 1.0), 450.0);
    assert!(separate_pair(&light, &flyer).is_none());
    let long = actor(spot, Vec3::ZERO, (3.0, 0.5), 200.0);
    let beside = actor(spot, Vec3::new(0.0, 0.0, 1.5), (3.0, 0.5), 200.0);
    assert!(
        separate_pair(&long, &beside).is_none(),
        "two long bodies 1.5 m apart side by side pushed each other"
    );
    let ahead = actor(spot, Vec3::new(7.5, 0.0, 0.0), (3.0, 0.5), 200.0);
    assert!(
        separate_pair(&long, &ahead).is_none(),
        "two bodies nose to tail with air between them pushed each other"
    );
    let inside = actor(spot, Vec3::new(2.5, 0.0, 0.6), (0.0, 0.5), 200.0);
    let (pa, pb) = separate_pair(&long, &inside).expect("a body in the flank of another");
    assert!(pa.y < 0.0 && pb.y > 0.0, "{pa} {pb}");
}

/// Every creature small enough to be met as one capsule stays outside the robot at its drawn nose,
/// and from where the push leaves it its bite still takes the robot on.
#[test]
fn heavy_and_light_beasts_stop_outside_player_within_bite_reach() {
    let (_, globe, life) = planet(true);
    let life = life.unwrap();
    let spot = Spot::at(DVec3::Y, globe.radius());
    let robot = spot.planet(Vec3::Y * 0.9);
    let small = life.species.iter().filter(|s| s.body.length < 4.5);
    assert!(small.clone().count() > 0, "no small species");
    for species in small {
        let rest = frames(&species.body.parts);
        let drawn = Drawn {
            body: &species.body,
            rest: &rest,
        };
        let (front, back, radius) = drawn.spine();
        let clear = radius + BODY_RADIUS;
        let mut at = Vec3::new(-(front + clear - 0.1), 0.0, 0.0);
        let shape = (&species.body, (front, back, radius));
        let push = push_from_robot(&spot, (at, Vec2::X), shape, robot).expect("nose in the robot");
        at += Vec3::new(push.x, 0.0, push.y);
        let off = -at.x;
        assert!((off - front - clear).abs() < 1e-3, "{off} m off");
        assert!(off >= drawn.fore() + BODY_RADIUS - 1e-3);
        assert!(Kind::Bite.fits(&drawn, (Vec2::X * off, Vec2::X)));
    }
}
