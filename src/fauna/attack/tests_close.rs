//! Tests of closing in, run through the walk and the attacks as the game runs them: an animal that
//! goes for the robot runs up to where its attack reaches and lands a blow, and one that stands its
//! ground goes for a robot that comes within its guard, never for one far off. A run at the robot
//! across a ledge or into a rock is refused before it starts.

use std::time::Duration;

use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DVec3, Vec3Swizzles};
use bevy::prelude::*;

use super::fight::moves::Move;
use super::kinds::Kind;
use super::limbs::Broken;
use super::pounce::attack;
use super::rig::{G, flat, on, open};
use super::span::Drawn;
use super::timing::Attacking;
use crate::audio::{Impact, Sound};
use crate::avatar::blow::Blow;
use crate::combat::{Evade, Swing};
use crate::fauna::beast::Beast;
use crate::fauna::rig::app_of;
use crate::fauna::rig::planet;
use crate::fauna::senses::{Focus, Stance};
use crate::fauna::stage::{put, run};
use crate::fauna::walk::walk;
use crate::fauna::want::Lead;
use crate::life::Species;
use crate::life::body::Locomotion;
use crate::life::body::frames;
use crate::player::{BODY_LENGTH, BODY_RADIUS};
use crate::space::Clock;
use crate::world::Terrain;

/// Metres the middle of a robot standing on the ground is over it: half its capsule and its radius.
const STANDS: f32 = 0.5 * BODY_LENGTH + BODY_RADIUS;

/// Returns true for a walker that bites and is not the largest animal of its planet, which fights
/// through its own combos (see `super::boss`) rather than the turns these tests drive.
fn biter(species: &Species) -> bool {
    let walks = species.body.locomotion == Locomotion::Walk;
    walks && !species.boss && Kind::Bite.can(species, Broken::default())
}

/// Returns an app with a herd of walkers that bite drawn around the robot, the key of one of them,
/// its bite reach, and the planet position `metres` straight ahead of it, where the robot now stands on
/// the ground: not floating over the height the animal stood at, which a slope between them would put
/// out of reach of its head.
fn meet(metres: impl Fn(f32) -> f32) -> (App, (u64, u8), f32, DVec3) {
    let (mut app, herd) = app_of(true, biter);
    assert!(herd.is_some(), "no herd of walkers that bite");
    app.add_message::<Blow>()
        .add_message::<Impact>()
        .add_message::<Swing>()
        .add_message::<Evade>()
        .add_message::<Sound>();
    run(&mut app, 3.0, 1.0 / 30.0);
    let world = app.world_mut();
    let mut beasts = world.query::<&Beast>();
    let terrain = world.resource::<Terrain>();
    let life = terrain.globe().life().expect("the rig's planet lives");
    let found = beasts.iter(world).find_map(|b| {
        let species = life.species.get(usize::from(b.index))?;
        let herded = matches!(b.lead, Lead::Herd { .. }) && !b.fade.leaving();
        let reach = Kind::Bite.reach(&Drawn::of(b, species));
        let way = (b.motion.root.turn * Vec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(Vec3::NEG_Z);
        let ahead = b.motion.root.at + way * metres(reach);
        let ground = b.spot.ground(terrain, ahead.xz());
        let ahead = ahead.with_y(ground + STANDS);
        (herded && biter(species)).then(|| (b.lead.key(), reach, b.spot.planet(ahead)))
    });
    let (key, reach, at) = found.expect("a drawn walker that bites");
    put(&mut app, at);
    (app, key, reach, at)
}

/// Prints, twice a second of `frame`s, how far `beast` stands from the robot, `metres`, whether it
/// holds its turn and stands still, and the move it is `going` through, so a failed close shows why.
fn trace(frame: u32, metres: f32, (beast, going): (&Beast, Option<&Attacking>)) {
    if frame.is_multiple_of(15) {
        let stand = beast.mood.stand;
        let move_of = going.map(|a| (a.mv, a.t, a.wind, a.struck));
        println!(
            "{frame}: {metres:.2} m, turn {}, still {}, {move_of:?}",
            stand.turn, stand.still
        );
    }
}

/// Runs the attacks and the walk for `seconds` in frames of a thirtieth of a second, the animal `key`
/// held in `stance` towards the robot at planet position `robot`. Returns the least metres between
/// them along the ground and the blows that landed.
fn hold(
    app: &mut App,
    (key, stance): ((u64, u8), Stance),
    robot: DVec3,
    seconds: f32,
) -> (f32, usize) {
    let mut least = f32::MAX;
    for frame in 0..(seconds * 30.0) as u32 {
        let world = app.world_mut();
        let dt = 1.0 / 30.0;
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(dt));
        world.resource_mut::<Clock>().seconds += f64::from(dt);
        let mut beasts = world.query::<(&mut Beast, Option<&Attacking>)>();
        for (mut beast, going) in beasts.iter_mut(world).filter(|b| b.0.lead.key() == key) {
            let at = beast.spot.local(robot);
            beast.wits.stance = stance;
            beast.wits.focus = Some(Focus { at, aware: 1.0 });
            let metres = (at - beast.motion.root.at).with_y(0.0).length();
            least = least.min(metres);
            trace(frame, metres, (&*beast, going));
        }
        world.run_system_once(attack).expect("the attacks run");
        world.run_system_once(walk).expect("the walk runs");
    }
    let blows = app
        .world_mut()
        .resource_mut::<Messages<Blow>>()
        .drain()
        .count();
    (least, blows)
}

/// An animal that goes for a robot 9 m ahead runs up to it, until the skin of the robot is within the
/// reach of its bite as its body is drawn, and lands a blow within seven seconds: five to run up at
/// its top speed, then a wind-up of half a second and the strike.
#[test]
fn an_attacker_runs_in_and_strikes() {
    let (mut app, key, reach, robot) = meet(|_| 9.0);
    let (least, blows) = hold(&mut app, (key, Stance::Attack), robot, 7.0);
    println!("closed to {least:.2} m, bite reach {reach:.2} m, {blows} blows");
    assert!(
        least <= reach + BODY_RADIUS,
        "stopped {least} m off, its bite reaches {reach} m"
    );
    assert!(blows > 0, "no blow landed");
}

/// An animal that stands its ground faces a robot 25 m off and stays put, but goes for one that comes
/// within two metres past its bite, and lands a blow.
#[test]
fn a_standing_animal_goes_for_a_robot_too_near() {
    let (mut app, key, _, far) = meet(|_| 25.0);
    let (least, blows) = hold(&mut app, (key, Stance::Threaten), far, 3.0);
    assert!(least > 23.0 && blows == 0, "went for a robot {least} m off");
    let (mut app, key, reach, near) = meet(|reach| reach + 2.0);
    let (least, blows) = hold(&mut app, (key, Stance::Threaten), near, 4.0);
    println!("closed to {least:.2} m, bite reach {reach:.2} m, {blows} blows");
    assert!(blows > 0, "no blow on a robot {} m off", reach + 2.0);
}

/// The largest animal of the rig planet refuses a charge at a robot past a 4 m drop one body length
/// ahead, but charges a robot on the near side of it, and on flat ground charges no robot past a
/// rock its whiskers felt.
#[test]
fn a_charge_over_a_ledge_is_refused() {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    let boss = life
        .species
        .iter()
        .find(|s| s.boss)
        .expect("a largest animal");
    let rest = frames(&boss.body.parts);
    let drawn = Drawn {
        body: &boss.body,
        rest: &rest,
    };
    let edge = 1.5 * boss.body.length;
    let ledge = move |p: Vec2| if p.x > edge { -4.0 } else { 0.0 };
    let ground = on(&ledge, &open, None);
    let (past, near) = (Vec2::X * (edge + 6.0), Vec2::X * 0.4 * edge);
    assert!(
        !Move::Charge.room(&ground, &drawn, (Vec3::ZERO, past), G),
        "ran off the ledge"
    );
    assert!(
        Move::Charge.room(&ground, &drawn, (Vec3::ZERO, near), G),
        "refused the near side"
    );
    let rock = |_: Vec2| 0.2 * edge;
    let blocked = on(&flat, &rock, None);
    assert!(
        !Move::Charge.room(&blocked, &drawn, (Vec3::ZERO, past), G),
        "ran into a rock"
    );
}
