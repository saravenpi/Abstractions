//! Tests of an attack run as the game runs it: an animal that goes for the robot winds up and lands
//! one blow on it, also when the robot of another player stands in the world.

use std::time::Duration;

use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::kinds::Kind;
use super::limbs::Broken;
use super::pounce::attack;
use super::touch::rod;
use super::tune::{CONTACT, SPREAD, WEIGHT};
use super::{Attacking, Dead};
use crate::audio::{Impact, Sound};
use crate::avatar::blow::Blow;
use crate::avatar::{Avatar, AvatarPose};
use crate::combat::{Evade, Phase, Swing};
use crate::condition::tune::{BLUNT, CUT, PLATE};
use crate::condition::{Condition, Part};
use crate::fauna::beast::Beast;
use crate::fauna::rig::app_of;
use crate::fauna::senses::{Focus, Stance};
use crate::fauna::stage::{put, run};
use crate::fauna::want::Lead;
use crate::life::Species;
use crate::life::body::{Body, PartKind};
use crate::player::{BODY_RADIUS, Player};
use crate::space::Anchor;
use crate::world::Terrain;

/// Returns true when a body of `species` can bite.
fn bites(species: &Species) -> bool {
    Kind::Bite.can(species, Broken::default())
}

/// Returns the foremost point of the head and the jaw of `beast` as its `body` is drawn now, in its
/// frame, and the thickness of the part there.
fn nose(beast: &Beast, body: &Body) -> (Vec3, f32) {
    let ahead = beast.motion.root.turn * Vec3::NEG_Z;
    let pose = beast.motion.pose(body);
    let mouth = |kind: PartKind| matches!(kind, PartKind::Head | PartKind::Jaw);
    let heads = body.parts.iter().zip(pose).filter(|(p, _)| mouth(p.kind));
    let ends = heads.flat_map(|(part, placed)| {
        let rod = rod(part, placed);
        [(rod.from, rod.radius), (rod.to, rod.radius)]
    });
    ends.max_by(|a, b| a.0.dot(ahead).total_cmp(&b.0.dot(ahead)))
        .unwrap_or((beast.motion.root.at, 0.0))
}

/// Makes the first living animal of `app` that can bite go for a point straight ahead of its nose as
/// it is drawn: on the tip of the nose when `past` is 0, else `past` metres of air past where the
/// nose gets to in a bite, with the skin of a robot standing there. Returns that point and the place
/// of the animal, both as render positions.
fn provoke(app: &mut App, past: f32) -> Option<(Vec3, Vec3)> {
    let world = app.world_mut();
    let (terrain, anchor) = (
        world.resource::<Terrain>().clone(),
        *world.resource::<Anchor>(),
    );
    let life = terrain.globe().life()?;
    let mut beasts = world.query_filtered::<&mut Beast, Without<Dead>>();
    let mut found = None;
    for mut beast in beasts.iter_mut(world) {
        let species = life.species.get(usize::from(beast.index));
        let Some(species) = species.filter(|s| bites(s) && matches!(beast.lead, Lead::Herd { .. }))
        else {
            continue;
        };
        let ahead = (beast.motion.root.turn * Vec3::NEG_Z).with_y(0.0);
        let (tip, thick) = nose(&beast, &species.body);
        let lean = WEIGHT * species.body.length;
        let off = [0.0, past + thick + BODY_RADIUS + CONTACT + lean][usize::from(past > 0.0)];
        let at = tip + ahead.normalize_or(Vec3::NEG_Z) * off;
        beast.wits.stance = Stance::Attack;
        beast.wits.focus = Some(Focus { at, aware: 1.0 });
        let render = |local: Vec3| anchor.to_render(beast.spot.planet(local));
        found = Some((render(at), render(beast.motion.root.at)));
        break;
    }
    found
}

/// Runs the attacks alone for `seconds`, in frames of a thirtieth of a second, with the dodges the
/// animals watch and the roars they give.
fn fight(app: &mut App, seconds: f32) {
    app.add_message::<Evade>().add_message::<Sound>();
    for _ in 0..(seconds * 30.0) as u32 {
        let world = app.world_mut();
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(1.0 / 30.0));
        world.run_system_once(attack).expect("the attacks run");
    }
}

/// An animal that goes for the local robot, its nose on it, winds up and lands its blow on it. The
/// robot of another player, a body with no player of this machine, stands nearer the animal: the
/// attack still runs, and the blow lands on the local robot, the one this machine answers for.
#[test]
fn an_animal_strikes_the_local_robot_with_another_player_near() {
    let (mut app, herd) = app_of(true, bites);
    assert!(herd.is_some(), "no herd of a species that bites");
    app.add_message::<Blow>()
        .add_message::<Impact>()
        .add_message::<Swing>();
    run(&mut app, 3.0, 1.0 / 30.0);
    let (target, animal) = provoke(&mut app, 0.0).expect("a living animal that bites");
    let anchor = *app.world().resource::<Anchor>();
    put(&mut app, anchor.to_frame(target));
    let other = Transform::from_translation(animal.lerp(target, 0.3));
    let world = app.world_mut();
    world.spawn((Avatar, AvatarPose::default(), other));
    let mut players = world.query_filtered::<(), With<Player>>();
    assert_eq!(players.iter(world).count(), 1);
    fight(&mut app, 0.2);
    let mut winding = app.world_mut().query::<&Attacking>();
    assert!(winding.iter(app.world()).count() >= 1, "no attack began");
    fight(&mut app, 4.0);
    let world = app.world_mut();
    let blows: Vec<Blow> = world.resource_mut::<Messages<Blow>>().drain().collect();
    assert!(!blows.is_empty(), "no blow landed");
    for blow in &blows {
        assert!(blow.joules > 0.0 && blow.momentum > 0.0, "{blow:?}");
        assert!(blow.at.distance(target) <= SPREAD + 0.05, "{blow:?}");
    }
    let swings: Vec<Swing> = world.resource_mut::<Messages<Swing>>().drain().collect();
    let told = |phase: Phase| swings.iter().any(|s| s.phase == phase);
    assert!(told(Phase::Windup) && told(Phase::Active), "{swings:?}");
}

/// A blow that lands lowers the robot's frame where it strikes by its energy over the plate of that part,
/// as `crate::avatar::hurt` applies it: the torso of a fresh robot loses that share for every blow of a
/// biting animal. The blow makes no sound here: the robot hears it once it is judged, so a dodged
/// blow is silent.
#[test]
fn a_landed_blow_lowers_the_frame() {
    let (mut app, _) = app_of(true, bites);
    app.add_message::<Blow>()
        .add_message::<Impact>()
        .add_message::<Swing>();
    run(&mut app, 3.0, 1.0 / 30.0);
    let (target, _) = provoke(&mut app, 0.0).expect("a living animal that bites");
    let anchor = *app.world().resource::<Anchor>();
    put(&mut app, anchor.to_frame(target));
    app.world_mut().resource_mut::<Messages<Impact>>().clear();
    fight(&mut app, 4.0);
    let silent = app.world().resource::<Messages<Impact>>().is_empty();
    assert!(silent, "the blow was heard before it was judged");
    let blows: Vec<Blow> = app
        .world_mut()
        .resource_mut::<Messages<Blow>>()
        .drain()
        .collect();
    assert!(!blows.is_empty(), "no blow landed");
    for blow in &blows {
        let mut frame = Condition::default();
        let lost = frame.hurt(Part::Torso, blow.joules, blow.cut);
        let reach = if blow.cut { CUT } else { BLUNT };
        let expected = (blow.joules * reach / PLATE[Part::Torso as usize]).min(1.0);
        assert!((lost - expected).abs() < 1e-6, "{lost} lost for {blow:?}");
        assert!((frame.of(Part::Torso) - (1.0 - expected)).abs() < 1e-6);
        assert!(lost > 0.0, "a bite took nothing of the torso");
    }
}

/// An animal already attacking a remote player lands its sound without emitting a [`Blow`] onto the
/// local robot standing far away.
#[test]
fn an_attacking_animal_hits_a_remote_player_without_hurting_local() {
    let (mut app, _) = app_of(true, bites);
    app.add_message::<Blow>()
        .add_message::<Impact>()
        .add_message::<Swing>();
    run(&mut app, 3.0, 1.0 / 30.0);
    let (target, animal) = provoke(&mut app, 0.0).expect("a living animal that bites");
    let anchor = *app.world().resource::<Anchor>();
    put(&mut app, anchor.to_frame(animal) + DVec3::X * 200.0);
    let world = app.world_mut();
    world.spawn((
        Avatar,
        AvatarPose::default(),
        Transform::from_translation(target),
    ));
    let attacker = world
        .query_filtered::<(Entity, &Beast), Without<Dead>>()
        .iter(world)
        .find(|(_, b)| b.wits.focus.is_some())
        .map(|(e, _)| e)
        .expect("provoked attacker");
    world
        .entity_mut(attacker)
        .insert(Attacking::begin(Kind::Bite, 1.0, 9.8));
    fight(&mut app, 4.0);
    let world = app.world_mut();
    let blows: Vec<Blow> = world.resource_mut::<Messages<Blow>>().drain().collect();
    let impacts: Vec<Impact> = world.resource_mut::<Messages<Impact>>().drain().collect();
    assert!(blows.is_empty(), "remote hurt local: {blows:?}");
    assert!(!impacts.is_empty(), "remote attack played no impact sound");
}

/// An animal that bites at a robot standing one metre of air past where its nose gets to lands
/// nothing: no blow and no sound, however the attack began.
#[test]
fn a_bite_one_metre_short_of_the_robot_lands_nothing() {
    let (mut app, _) = app_of(true, bites);
    app.add_message::<Blow>()
        .add_message::<Impact>()
        .add_message::<Swing>();
    run(&mut app, 3.0, 1.0 / 30.0);
    let (target, _) = provoke(&mut app, 1.0).expect("a living animal that bites");
    let anchor = *app.world().resource::<Anchor>();
    put(&mut app, anchor.to_frame(target));
    let world = app.world_mut();
    let attacker = world
        .query_filtered::<(Entity, &Beast), Without<Dead>>()
        .iter(world)
        .find(|(_, b)| b.wits.focus.is_some())
        .map(|(e, _)| e)
        .expect("provoked attacker");
    world
        .entity_mut(attacker)
        .insert(Attacking::begin(Kind::Bite, 1.0, 9.8));
    fight(&mut app, 4.0);
    let world = app.world_mut();
    let blows = world.resource_mut::<Messages<Blow>>().drain().count();
    let sounds = world.resource_mut::<Messages<Impact>>().drain().count();
    assert_eq!(
        (blows, sounds),
        (0, 0),
        "a bite landed through a metre of air"
    );
}
