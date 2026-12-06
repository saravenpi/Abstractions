//! A robot and a giant: it stands on the drawn back of the largest animal of the test planet and is
//! carried while the giant walks and turns, and it pulls itself up onto a ledge of hide it jumps
//! into, where a ledge of rock as high stops it.

use avian3d::prelude::*;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::climbing::{FLOOR, SOLES, put, soles, stage, walk};
use super::footing::frame;
use super::riding::{FPS, ridden};
use super::stage::body;
use crate::fauna::{PartBulk, back, carry, giant, pose};
use crate::player::asks::gather;
use crate::sim::{Intent, PlayerId};
use crate::space::{Anchor, Deck, Location, Placed, Travel};
use crate::universe::BodyId;
use crate::world::ANIMALS;

/// Metres a second the giant plods ahead at.
const PACE: f64 = 1.5;

/// Radians a second the giant turns at while it walks.
const TURN: f64 = 0.3;

/// Frames the robot stands on the still giant before it walks.
const SETTLE: usize = 10;

/// Metres the robot may move against the back of the giant while it rides it.
const HELD: f32 = 0.05;

/// Height in metres of the ledge the robot jumps at: over a jump, under a jump and a pull-up.
const LEDGE: f32 = 1.6;

/// The giant of the stage.
struct Giant {
    /// Its root, which walks.
    root: Entity,
    /// Its torso, which the robot stands on.
    torso: Entity,
    /// Where the torso sits on the root.
    place: Transform,
    /// Where its root stands before it walks, in the anchor frame.
    start: DVec3,
}

/// Where the giant walks this frame: its root, its pose in the anchor frame, its torso and the place
/// of its torso on it.
#[derive(Resource, Clone, Copy)]
struct Stride {
    /// Its root.
    root: Entity,
    /// The pose of its root in the anchor frame.
    placed: Placed,
    /// Its torso.
    torso: Entity,
    /// Where the torso sits on the root.
    place: Transform,
}

/// Poses the giant where [`Stride`] puts it, in `Update` before the animals are carried, where the
/// walk of the game poses every animal: a root moved before the physics step would be met by the
/// collider of its torso seated the frame before, which the physics writes back onto the torso.
fn stride(
    stride: Option<Res<Stride>>,
    anchor: Res<Anchor>,
    mut roots: Query<&mut Placed>,
    mut transforms: Query<&mut Transform>,
) {
    let Some(stride) = stride else {
        return;
    };
    let drawn = Transform::from_translation(anchor.to_render(stride.placed.pos))
        .with_rotation(anchor.rotation_to_render(stride.placed.rot));
    if let Ok(mut placed) = roots.get_mut(stride.root) {
        *placed = stride.placed;
    }
    if let Ok(mut transform) = transforms.get_mut(stride.root) {
        *transform = drawn;
    }
    if let Ok(mut transform) = transforms.get_mut(stride.torso) {
        *transform = stride.place;
    }
}

/// Spawns the giant with its root at render position `ground` and its torso of `shape` at `place`
/// on it, carried as the game carries it, and returns its root and its torso.
fn raise(app: &mut App, (shape, place): (Collider, Transform), ground: Vec3) -> (Entity, Entity) {
    let anchor = *app.world().resource::<Anchor>();
    let rooted = Placed {
        pos: anchor.to_frame(ground),
        rot: DQuat::IDENTITY,
    };
    let world = app.world_mut();
    let root = world
        .spawn((rooted, Transform::from_translation(ground)))
        .id();
    let layers = CollisionLayers::new(ANIMALS, LayerMask::ALL);
    let body = (PartBulk, RigidBody::Kinematic, shape, layers);
    let torso = world
        .spawn((body, Deck::default(), place, ChildOf(root)))
        .id();
    app.insert_resource(Location {
        body: BodyId::default(),
        travel: Travel::OnFoot,
    })
    .add_systems(Update, (stride, carry).chain().before(gather));
    (root, torso)
}

/// Returns the stage with the torso of the giant over the ground, the robot standing 5 cm over the
/// middle of its back, and the giant.
fn mounted() -> (App, Giant) {
    let mut app = stage(FPS);
    let (shape, place) = back(&giant());
    let ground = Vec3::Y * (FLOOR + 1.0);
    let middle = ground + place.translation;
    let from = middle + Vec3::Y * 100.0;
    let hit = shape.cast_ray(middle, place.rotation, from, Vec3::NEG_Y, 200.0, true);
    let top = from.y - hit.expect("the back is under the robot").0;
    let (root, torso) = raise(&mut app, (shape, place), ground);
    put(&mut app, middle.with_y(top + SOLES + 0.05));
    let start = app.world().resource::<Anchor>().to_frame(ground);
    let giant = Giant {
        root,
        torso,
        place,
        start,
    };
    (app, giant)
}

/// Walks the giant ahead and turns it for `frames` frames from frame `from`, after it stood still
/// for [`SETTLE`] frames, posing it in `Update` each frame as the walk of the game poses every
/// animal, see [`stride`], and returns where the robot is against the back after each: its place
/// in the axes of the torso, in metres from it.
fn ride(app: &mut App, giant: &Giant, (from, frames): (usize, usize)) -> Vec<Vec3> {
    let anchor = *app.world().resource::<Anchor>();
    let mut seen = Vec::with_capacity(frames);
    for index in from..from + frames {
        let time = (index + 1).saturating_sub(SETTLE) as f64 / FPS;
        let placed = Placed {
            pos: giant.start + DVec3::NEG_Z * PACE * time,
            rot: DQuat::from_rotation_y(TURN * time),
        };
        app.insert_resource(Stride {
            root: giant.root,
            placed,
            torso: giant.torso,
            place: giant.place,
        });
        walk(app, 0.0, 1);
        let (transform, ..) = body(app, PlayerId::LOCAL);
        let torso = pose(&placed, &giant.place);
        let local = torso.rot.inverse() * (anchor.to_frame(transform.translation) - torso.pos);
        seen.push(local.as_vec3());
    }
    seen
}

/// A robot on the back of a giant stands on its torso, and while the giant plods 4.5 m ahead and
/// turns half a radian it stays within 5 cm of where it stood on the back, on its feet.
#[test]
fn a_robot_rides_the_back_of_a_walking_giant() {
    let (mut app, giant) = mounted();
    let settled = ride(&mut app, &giant, (0, SETTLE));
    assert_eq!(
        ridden(&mut app),
        Some(giant.torso),
        "the robot does not stand on the back"
    );
    let place = settled[SETTLE - 1];
    let seen = ride(&mut app, &giant, (SETTLE, 180));
    for at in &seen {
        assert!(at.distance(place) < HELD, "{at} against {place}");
    }
    let (_, motion, _) = body(&mut app, PlayerId::LOCAL);
    assert!(motion.grounded, "the robot fell off its feet");
    assert_eq!(ridden(&mut app), Some(giant.torso));
}

/// Returns the height of the soles over the ground a second and a half after the robot, pressed
/// against a ledge [`LEDGE`] metres high, jumps once: a ledge of hide when `hide`, else of rock.
fn jumped_at(hide: bool) -> f32 {
    let mut app = stage(FPS);
    let size = Vec3::new(4.0, LEDGE, 10.0);
    let centre = Vec3::new(0.0, FLOOR + LEDGE * 0.5, -0.45 - size.z * 0.5);
    let ledge = (RigidBody::Static, Collider::cuboid(size.x, size.y, size.z));
    let mut spawned = app
        .world_mut()
        .spawn((ledge, Transform::from_translation(centre)));
    if hide {
        spawned.insert(CollisionLayers::new(ANIMALS, LayerMask::ALL));
    }
    let ahead = Intent::Move {
        forward: 1.0,
        strafe: 0.0,
    };
    for index in 0..90 {
        let jump = [ahead, Intent::Jump];
        frame(
            &mut app,
            if index == SETTLE {
                &jump[..]
            } else {
                &jump[..1]
            },
        );
    }
    soles(&body(&mut app, PlayerId::LOCAL).0)
}

/// A robot that jumps against a ledge of hide too high for its jump pulls itself up onto it; a
/// ledge of rock as high stops it at its foot.
#[test]
fn a_robot_pulls_itself_up_onto_a_ledge_of_hide() {
    let on = jumped_at(true);
    assert!(
        (on - LEDGE).abs() < 0.1,
        "the robot stands {on} m up, not on the hide"
    );
    let off = jumped_at(false);
    assert!(
        off < 0.2,
        "the robot stands {off} m up on rock it cannot climb"
    );
}
