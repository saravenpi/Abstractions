//! A body on the deck of a hull that flies: it is carried at a steady speed and through a turn,
//! the air of a fast flight slides it back and vacuum does not, and a body that steps off the
//! deck keeps the speed of the hull.

use avian3d::prelude::*;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::climbing::{SOLES, put, stage, walk};
use super::stage::body;
use crate::player::Ride;
use crate::player::asks::gather;
use crate::sim::PlayerId;
use crate::space::{Anchor, Deck, Location, Placed, Travel, track};
use crate::universe::BodyId;
use crate::wind::Thickness;

/// Frames a second of the stage.
pub(super) const FPS: f64 = 60.0;

/// Size of the deck in metres: long along its flight, a wing wide, half a metre thick.
const DECK: Vec3 = Vec3::new(400.0, 0.5, 8.0);

/// Render height of the centre of the deck, well over the ground of the stage.
const HEIGHT: f32 = 20.0;

/// Returns a stage with a deck in the air under the body, which the decks are tracked on before
/// the body moves, and that deck. The body is on foot and rests 5 cm over the deck.
pub(super) fn aloft() -> (App, Entity) {
    let mut app = stage(FPS);
    let anchor = *app.world().resource::<Anchor>();
    let at = Transform::from_xyz(0.0, HEIGHT, 0.0);
    let placed = Placed {
        pos: anchor.to_frame(at.translation),
        rot: DQuat::IDENTITY,
    };
    let shape = Collider::cuboid(DECK.x, DECK.y, DECK.z);
    let hull = (RigidBody::Kinematic, shape, placed, Deck::default(), at);
    let hull = app.world_mut().spawn(hull).id();
    app.insert_resource(Location {
        body: BodyId::default(),
        travel: Travel::OnFoot,
    })
    .add_systems(Update, track.before(gather));
    put(&mut app, Vec3::Y * (HEIGHT + DECK.y * 0.5 + SOLES + 0.05));
    (app, hull)
}

/// Flies the hull for `frames` frames, each one putting it at `pose` of the seconds flown since
/// `from` frames, the body walking `forward` (1 ahead, 0 standing), and returns where the body
/// is against the deck after each: its place in the axes of the hull, in metres from its origin.
pub(super) fn fly(
    (app, hull): (&mut App, Entity),
    (pose, forward): (&dyn Fn(f64) -> (DVec3, DQuat), f32),
    (from, frames): (usize, usize),
) -> Vec<Vec3> {
    let anchor = *app.world().resource::<Anchor>();
    let start = anchor.to_frame(Vec3::Y * HEIGHT);
    let mut seen = Vec::with_capacity(frames);
    for frame in from..from + frames {
        let (moved, rot) = pose((frame + 1) as f64 / FPS);
        let pos = start + moved;
        *app.world_mut().get_mut::<Placed>(hull).unwrap() = Placed { pos, rot };
        walk(app, forward, 1);
        let (transform, ..) = body(app, PlayerId::LOCAL);
        let local = rot.inverse() * (anchor.to_frame(transform.translation) - pos);
        seen.push(local.as_vec3());
    }
    seen
}

/// Returns the pose of a hull that flew straight along x at `speed` metres per second.
pub(super) fn straight(speed: f64) -> impl Fn(f64) -> (DVec3, DQuat) {
    move |time| (DVec3::X * speed * time, DQuat::IDENTITY)
}

/// Returns the hull the body rides.
pub(super) fn ridden(app: &mut App) -> Option<Entity> {
    let world = app.world_mut();
    let mut rides = world.query::<&Ride>();
    rides.single(world).ok().and_then(Ride::deck)
}

/// A body on a hull that flies at a steady 20 m/s stays within 3 cm of its place on the deck
/// over 120 frames, on its feet, while the hull carries it 40 m.
#[test]
fn a_body_stays_in_place_on_a_hull_at_a_steady_speed() {
    let (mut app, hull) = aloft();
    let pose = straight(20.0);
    let settled = fly((&mut app, hull), (&pose, 0.0), (0, 10));
    let seen = fly((&mut app, hull), (&pose, 0.0), (10, 120));
    let place = settled[9];
    for at in &seen {
        assert!(at.distance(place) < 0.03, "{at} against {place}");
    }
    assert_eq!(ridden(&mut app), Some(hull));
    let (transform, motion, _) = body(&mut app, PlayerId::LOCAL);
    assert!(motion.grounded && motion.velocity.length() < 0.01);
    assert!(transform.translation.x > 40.0, "{}", transform.translation);
}

/// A body 3 m out from the axis of a hull that turns a quarter turn in three seconds goes
/// round with it and keeps its place on the deck.
#[test]
fn a_body_goes_round_with_a_hull_that_turns() {
    let (mut app, hull) = aloft();
    put(
        &mut app,
        Vec3::new(3.0, HEIGHT + DECK.y * 0.5 + SOLES + 0.05, 0.0),
    );
    let turn = |time: f64| (DVec3::ZERO, DQuat::from_rotation_y(0.5 * time));
    let settled = fly((&mut app, hull), (&turn, 0.0), (0, 10));
    let seen = fly((&mut app, hull), (&turn, 0.0), (10, 180));
    for at in &seen {
        assert!(at.distance(settled[9]) < 0.05, "{at}");
    }
    let (transform, ..) = body(&mut app, PlayerId::LOCAL);
    assert!(transform.translation.z < -2.5, "{}", transform.translation);
}

/// At 100 m/s in the air of the planet the wind slides the body back along the deck; without
/// air the same flight leaves it where it stands.
#[test]
fn fast_flight_slides_the_body_back_in_air_and_not_in_vacuum() {
    let pose = straight(100.0);
    let (mut app, hull) = aloft();
    let settled = fly((&mut app, hull), (&pose, 0.0), (0, 5));
    let seen = fly((&mut app, hull), (&pose, 0.0), (5, 60));
    assert!(seen[59].x < settled[4].x - 0.3, "{}", seen[59]);
    let (mut app, hull) = aloft();
    app.insert_resource(Thickness(0.0));
    let settled = fly((&mut app, hull), (&pose, 0.0), (0, 5));
    let seen = fly((&mut app, hull), (&pose, 0.0), (5, 60));
    assert!(seen[59].distance(settled[4]) < 0.03, "{}", seen[59]);
}

/// A body that walks off the side of a hull flying at 20 m/s leaves it with the speed of the
/// hull: on the frame it has no deck under it, it moves over the ground as fast as the hull.
#[test]
fn a_body_that_steps_off_keeps_the_speed_of_the_hull() {
    let (mut app, hull) = aloft();
    let pose = straight(20.0);
    fly((&mut app, hull), (&pose, 0.0), (0, 10));
    let mut frame = 10;
    while ridden(&mut app).is_some() && frame < 400 {
        let before = body(&mut app, PlayerId::LOCAL).0.translation;
        fly((&mut app, hull), (&pose, 1.0), (frame, 1));
        let after = body(&mut app, PlayerId::LOCAL).0.translation;
        let speed = (after.x - before.x) * FPS as f32;
        assert!(speed > 15.0, "frame {frame}: {speed} m/s");
        frame += 1;
    }
    assert!(frame < 400, "the body never left the deck");
    let (_, motion, gear) = body(&mut app, PlayerId::LOCAL);
    let kept = [motion.velocity.x, gear.state.velocity.x];
    assert!(kept.iter().all(|speed| *speed > 15.0), "{kept:?}");
}
