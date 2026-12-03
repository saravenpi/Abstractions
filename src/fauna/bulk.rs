//! The bulk of the animals near the robot: a drawn living animal within [`BULK_NEAR`] of the robot gets a
//! kinematic capsule from its drawn rump to its drawn nose, on the layer of the animals, so the body of the player and
//! the ship meet it instead of walking through it. Farther animals and carcasses have none, which keeps
//! the physics to the few the player can touch.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use super::Dead;
use super::attack::Drawn;
use super::beast::{Beast, Part};
use super::motion::Motion;
use super::tune::BULK_NEAR;
use crate::life::Species;
use crate::life::body::{Body, Locomotion};
use crate::player::Player;
use crate::screens::playing;
use crate::space::Anchor;
use crate::world::{ANIMALS, Terrain};

/// Minimum body length in metres that uses exact per-part cuboids instead of one torso capsule.
const MULTIPART_LEN: f32 = 4.5;

/// The capsule child of a drawn animal near the robot, kept on the root of the animal.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bulk(pub Entity);

/// Marks the capsule child of an animal.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shape;

/// Marks a living part child that currently carries its own exact kinematic cuboid collider.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PartBulk;

/// The capsules of the animals, moved with their bodies.
type Shapes<'w, 's> = Query<'w, 's, &'static mut Transform, (With<Shape>, Without<Player>)>;

/// Mesh bounds and multi-part collider state of each animal body part.
type PartBoxes<'w, 's> = Query<'w, 's, (Option<&'static Aabb>, Has<PartBulk>), With<Part>>;

/// Returns the radius and the length between its ends of the capsule of a body `length` long with hips
/// `height` high: as thick as four tenths of its hips, never wider than its length.
pub fn capsule(length: f32, height: f32) -> (f32, f32) {
    let radius = (0.4 * height).clamp(0.05, 0.5 * length.max(0.1));
    (radius, (length - 2.0 * radius).max(0.0))
}

/// Returns the physics of the body of an animal whose capsule has the `spine` of
/// [`Drawn::spine`]: a kinematic capsule from its drawn rump to its drawn nose, on the layer of the
/// animals.
pub fn bulk((front, back, radius): (f32, f32, f32)) -> impl Bundle {
    (
        RigidBody::Kinematic,
        Collider::capsule(radius, front + back),
        CollisionLayers::new(ANIMALS, LayerMask::ALL),
    )
}

/// Returns where the capsule of `body` lies in the frame of its animal moving as `motion`: along its
/// heading, midway between its drawn rump and nose as `spine` gives them, at the height of its hips
/// over its drawn origin on the ground, or on its drawn origin for a body that flies, swims or floats,
/// whose origin is the body itself.
fn torso(motion: &Motion, body: &Body, (front, back, _): (f32, f32, f32)) -> Transform {
    let grounded = matches!(
        body.locomotion,
        Locomotion::Walk | Locomotion::Slither | Locomotion::Ooze | Locomotion::Tumble
    );
    let lift = [0.0, body.height.max(0.05)][usize::from(grounded)];
    let middle = Vec3::new(0.0, lift, -0.5 * (front - back));
    Transform {
        translation: motion.root.place + motion.root.turn * middle,
        rotation: motion.root.turn * Quat::from_rotation_x(FRAC_PI_2),
        scale: Vec3::ONE,
    }
}

/// Gives the animal `entity`, drawn as `beast` of `species`, the capsule it should have when `near`
/// the robot, moves the one it has with it, or takes it away.
fn fit(
    commands: &mut Commands,
    (entity, beast, bulk): (Entity, &Beast, Option<&Bulk>),
    (species, near): (&Species, bool),
    shapes: &mut Shapes,
) {
    let body = &species.body;
    match (near, bulk) {
        (true, None) => {
            let spine = Drawn::of(beast, species).spine();
            let place = torso(&beast.motion, body, spine);
            let shape = (Shape, place, ChildOf(entity));
            let child = commands.spawn((shape, self::bulk(spine))).id();
            commands.entity(entity).insert(Bulk(child));
        }
        (true, Some(bulk)) => {
            if let Ok(mut place) = shapes.get_mut(bulk.0) {
                let spine = Drawn::of(beast, species).spine();
                place.set_if_neq(torso(&beast.motion, body, spine));
            }
        }
        (false, Some(bulk)) => {
            commands.entity(bulk.0).try_despawn();
            commands.entity(entity).remove::<Bulk>();
        }
        (false, None) => {}
    }
}

/// Returns the box collider of a part whose mesh has the bounds `aabb`, set on the middle of those bounds. A
/// part hangs from its joint, so a box centred on the joint covered the half of a leg above the hip and
/// nothing of the lower leg the robot walks into.
fn part_box(aabb: &Aabb) -> Collider {
    let size = (Vec3::from(aabb.half_extents) * 2.0).max(Vec3::splat(0.08));
    let shape = Collider::cuboid(size.x, size.y, size.z);
    Collider::compound(vec![(Vec3::from(aabb.center), Quat::IDENTITY, shape)])
}

/// Attaches exact kinematic cuboid colliders from each part's mesh AABB when `near`, or strips them.
fn fit_parts(commands: &mut Commands, beast: &Beast, near: bool, boxes: &PartBoxes) {
    for &part in beast.parts.iter().flatten() {
        let Ok((aabb, has)) = boxes.get(part) else {
            continue;
        };
        if near && !has {
            if let Some(aabb) = aabb {
                commands.entity(part).insert((
                    PartBulk,
                    RigidBody::Kinematic,
                    part_box(aabb),
                    CollisionLayers::new(ANIMALS, LayerMask::ALL),
                ));
            }
        } else if !near && has {
            commands
                .entity(part)
                .remove::<(PartBulk, RigidBody, Collider, CollisionLayers)>();
        }
    }
}

/// Gives the drawn living animals within [`BULK_NEAR`] plus their body length of the robot their
/// collision shapes (per-part cuboids for giants and bosses, a torso capsule for smaller fauna).
pub fn bulk_up(
    mut commands: Commands,
    (terrain, anchor): (Res<Terrain>, Res<Anchor>),
    robot: Query<&Transform, (With<Player>, Without<Shape>)>,
    beasts: Query<(Entity, &Beast, Option<&Bulk>, Has<Dead>)>,
    (mut shapes, boxes): (Shapes, PartBoxes),
) {
    let (Some(life), Ok(robot)) = (terrain.globe().life(), robot.single()) else {
        return;
    };
    let robot = anchor.to_frame(robot.translation);
    for (entity, beast, bulk, dead) in &beasts {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let here = beast.spot.planet(beast.motion.root.at);
        let reach = BULK_NEAR + f64::from(species.body.length);
        let near = !dead && here.distance(robot) < reach;
        if species.body.length >= MULTIPART_LEN || species.boss {
            fit_parts(&mut commands, beast, near, &boxes);
            if let Some(b) = bulk {
                commands.entity(b.0).try_despawn();
                commands.entity(entity).remove::<Bulk>();
            }
        } else {
            fit(
                &mut commands,
                (entity, beast, bulk),
                (species, near),
                &mut shapes,
            );
        }
    }
}

/// Registers the bulk of the animals: in play on a living planet, after the walk moved them.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        bulk_up
            .after(super::walk::walk)
            .run_if(playing)
            .run_if(super::gate::living)
            .run_if(any_with_component::<Beast>),
    );
}
