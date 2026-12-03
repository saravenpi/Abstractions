//! Tests of what an animal sees and hears: nothing behind it outside its field of view, less far in
//! the dark unless it is an animal of the night, and a shot from far beyond its steps.

use bevy::math::{DVec3, Vec2, Vec3};

use super::cues::heard;
use super::feel::{Senser, cone, sight};
use super::shots::Shots;
use super::tests::{fill, grazer, robot};
use super::tune::{EAR, SHOT};
use crate::fauna::rig::{planet, view};
use crate::life::{Activity, Guild};

/// A shot is heard from beyond 200 m.
const _: () = assert!(EAR * (1.0 + SHOT) > 200.0);

/// The flat ground of these tests.
fn flat(_: Vec2) -> f32 {
    -1.0
}

/// Returns an animal of `guild` that faces +X and sees `share` of its range.
fn facing(guild: Guild, share: f32) -> Senser {
    Senser {
        facing: Vec2::X,
        cone: cone(guild),
        sight: share,
        ..grazer(1.0)
    }
}

/// A hunter sees a quiet robot 25 m ahead of it and to its side, and not one right behind it; a
/// grazer, whose eyes look sideways, also sees one behind its shoulder, and neither sees one straight
/// behind. There is no wind, and the robot creeps too quietly to be heard.
#[test]
fn an_animal_sees_only_inside_its_field_of_view() {
    let seen =
        |me: &Senser, at: Vec3| fill(me, robot(me, at, (0.3, 0.2)), &flat, DVec3::ZERO).is_some();
    let (hunter, grazer) = (facing(Guild::Hunter, 1.0), facing(Guild::Grazer, 1.0));
    let (ahead, beside) = (Vec3::new(25.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 25.0));
    let (shoulder, behind) = (Vec3::new(-18.0, 0.0, 18.0), Vec3::new(-25.0, 0.0, 0.0));
    assert!(seen(&hunter, ahead) && seen(&hunter, beside));
    assert!(!seen(&hunter, shoulder) && !seen(&hunter, behind));
    assert!(seen(&grazer, ahead) && seen(&grazer, shoulder));
    assert!(!seen(&grazer, behind));
}

/// By night an animal of the day sees a quiet robot 15 m off and not one 40 m off, which it sees by
/// day; an animal of the night sees both, in any light.
#[test]
fn the_dark_shortens_sight_except_for_animals_of_the_night() {
    let seen = |share: f32, metres: f32| {
        let me = facing(Guild::Grazer, share);
        let quiet = robot(&me, Vec3::new(metres, 0.0, 0.0), (0.3, 0.2));
        fill(&me, quiet, &flat, DVec3::ZERO).is_some()
    };
    let (by_day, by_night) = (sight(Activity::Day, 1.0), sight(Activity::Day, 0.0));
    assert!(seen(by_day, 15.0) && seen(by_day, 40.0));
    assert!(seen(by_night, 15.0) && !seen(by_night, 40.0));
    let owl = sight(Activity::Night, 0.0);
    assert!(seen(owl, 40.0) && owl >= sight(Activity::Twilight, 0.0));
}

/// A shot makes the robot that fired it loud while it rings: it is heard 200 m off, where its steps
/// are not, and a robot 50 m from the shot is no louder for it. The shot stops ringing within a second.
#[test]
fn a_shot_is_heard_from_far() {
    let mut shots = Shots::default();
    let at = DVec3::new(0.0, 1.0e6, 0.0);
    assert!(!heard(1.0 + shots.loud(at), 200.0, 1.0));
    shots.fire(at);
    assert!(heard(1.0 + shots.loud(at), 200.0, 1.0));
    assert!(shots.loud(at + DVec3::X * 50.0) < 1e-6);
    let (body, globe, _) = planet(true);
    let anchor = view(&globe, body, DVec3::Y).1;
    shots.hear(None, &anchor, 1.0);
    assert!(shots.loud(at) < 1e-6);
}
