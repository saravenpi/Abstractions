//! Tests of the attacks of the largest animal in a session: the machine that steers it tells its
//! attack and the others start the same one at the same moment, a player who joins during the wind-up
//! sees it, and the attack neither stops nor starts twice when the machine that began it leaves.

use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{Act, Attack, BOSS_ATTACK, ClientMsg, Event, ServerMsg};
use bevy::math::DVec3;
use bevy::prelude::*;

use super::tests::YOU;
use super::tests::ground;
use super::tests_handoff::{client, pose};
use crate::fauna::motion::Motion;
use crate::fauna::rig::{planet, view};
use crate::fauna::senses::Wits;
use crate::fauna::{Beast, BossMind, BossSpecial, Fade, Lead, Mood, Spot, Temper};
use crate::net::link::Script;
use crate::space::Clock;
use crate::world::dither::Way;

/// The player of the second client: a higher number than [`YOU`].
const PEER: PlayerId = PlayerId(7);

/// Seconds two machines may differ on how far in an attack is.
const TOLERANCE: f32 = 0.3;

/// Puts the living planet of the fauna rig under `app` and spawns its largest animal there, at rest.
fn boss(app: &mut App) {
    let (body, globe, life) = planet(true);
    let life = life.expect("the rig's planet lives");
    let dir = DVec3::new(0.3, 0.9, 0.2).normalize();
    app.insert_resource(view(&globe, body, dir).0);
    let index = life.species.iter().position(|s| s.boss).expect("a boss");
    let species = &life.species[index];
    let beast = Beast {
        lead: Lead::Herd { id: 900, slot: 0 },
        index: index as u16,
        spot: Spot::at(dir, globe.radius()),
        motion: Motion::new(&species.body, Vec3::ZERO, Vec3::NEG_Z, 1),
        parts: Vec::new(),
        mood: Mood::default(),
        temper: Temper::of(species),
        wits: Wits::of(species),
        fade: Fade::new(Way::In, 0.0),
        cave: None,
    };
    app.world_mut().spawn((beast, BossMind::new()));
}

/// Returns the mind of the largest animal of `app`.
fn mind(app: &mut App) -> BossMind {
    let world = app.world_mut();
    let mut minds = world.query::<&BossMind>();
    *minds.single(world).expect("one boss")
}

/// Starts a stomp of the largest animal of `app`, 0.2 seconds in, as the machine that steers it does.
fn stomp(app: &mut App) {
    let (_, globe, life) = planet(true);
    let life = life.expect("the rig's planet lives");
    let species = life.species.iter().find(|s| s.boss).expect("a boss");
    let beat = BossSpecial::Stomp.beat(species, globe.gravity() as f32);
    let world = app.world_mut();
    let mut minds = world.query::<&mut BossMind>();
    let mut mind = minds.single_mut(world).expect("one boss");
    mind.begin(BossSpecial::Stomp, Vec3::NEG_Z, beat);
    mind.timer = 0.2;
}

/// Takes the attacks `from` told the server.
fn told(from: &Script) -> Vec<Attack> {
    let sent = std::mem::take(&mut from.lock().unwrap().sent);
    let attack = |msg: ClientMsg| match msg {
        ClientMsg::Hunt(Act::Attack(attack)) => Some(attack),
        _ => None,
    };
    sent.into_iter().filter_map(attack).collect()
}

/// Steps `app` once on the clock of `owner`, after the server told it `attacks`.
fn hear(app: &mut App, to: &Script, attacks: &[Attack], owner: &App) {
    let mut wire = to.lock().unwrap();
    for attack in attacks {
        let msg = ServerMsg::Hunt(Event::Attack(*attack));
        wire.events.push_back(ClientEvent::Message(msg));
    }
    drop(wire);
    app.insert_resource(*owner.world().resource::<Clock>());
    app.update();
}

/// The machine that steers the largest animal tells its stomp once as it begins, with the player it
/// goes for; a second machine starts the same attack within [`TOLERANCE`] of the first, and a third
/// that joins a second later gets the attack told again and starts it too.
#[test]
fn two_clients_see_the_same_attack_and_a_late_joiner_too() {
    let (mut a, wire_a) = client("boss-a", (YOU, PEER));
    let (mut b, wire_b) = client("boss-b", (PEER, YOU));
    boss(&mut a);
    boss(&mut b);
    stomp(&mut a);
    a.update();
    let first = told(&wire_a);
    assert_eq!((first[0].kind, first[0].target), (BOSS_ATTACK, Some(YOU)));
    hear(&mut b, &wire_b, &first, &a);
    let (shown, seen) = (mind(&mut a), mind(&mut b));
    assert_eq!(seen.active, Some(BossSpecial::Stomp));
    assert!(
        (seen.timer - shown.timer).abs() < TOLERANCE,
        "{} s in",
        seen.timer
    );
    let (mut late, wire_late) = client("boss-late", (PlayerId(9), YOU));
    boss(&mut late);
    for _ in 0..10 {
        a.update();
    }
    let again = told(&wire_a);
    assert_eq!(again.len(), 1, "one telling a second");
    hear(&mut late, &wire_late, &again, &a);
    assert_eq!(mind(&mut late).active, Some(BossSpecial::Stomp));
    hear(&mut b, &wire_b, &again, &a);
    assert!(
        (mind(&mut b).timer - seen.timer).abs() < 1e-6,
        "told twice, begun twice"
    );
}

/// When the machine that began an attack leaves, the machine that takes the animal over keeps the
/// attack where it is, and tells it on with the same start: it is neither cancelled nor begun again.
#[test]
fn an_owner_leaving_does_not_cancel_or_repeat_the_attack() {
    let (mut a, wire_a) = client("boss-gone-a", (YOU, PEER));
    let (mut b, wire_b) = client("boss-gone-b", (PEER, YOU));
    boss(&mut a);
    boss(&mut b);
    stomp(&mut a);
    a.update();
    let first = told(&wire_a);
    hear(&mut b, &wire_b, &first, &a);
    let before = mind(&mut b);
    let _ = told(&wire_b);
    let left = ClientEvent::Message(ServerMsg::Left(YOU));
    wire_b.lock().unwrap().events.push_back(left);
    for _ in 0..12 {
        b.update();
    }
    let after = mind(&mut b);
    assert_eq!(after.active, Some(BossSpecial::Stomp));
    assert!(after.timer >= before.timer, "the attack began again");
    let on = told(&wire_b);
    assert!(!on.is_empty(), "nobody tells the attack on");
    assert!(on.iter().all(|attack| attack.kind == BOSS_ATTACK));
}

/// Two machines that each began an attack before they knew who steers the animal end in the same
/// one: the machine that follows the animal drops its stomp for the charge it is told, and the
/// machine that steers it keeps its own attack when it is told another.
#[test]
fn the_attack_of_the_machine_that_steers_wins() {
    let (mut a, wire_a) = client("boss-race-a", (YOU, PEER));
    let (mut b, wire_b) = client("boss-race-b", (PEER, YOU));
    boss(&mut a);
    boss(&mut b);
    stomp(&mut a);
    stomp(&mut b);
    a.update();
    let mut charge = told(&wire_a)[0];
    charge.kind = BOSS_ATTACK + BossSpecial::Charge.code();
    hear(&mut a, &wire_a, &[charge], &b);
    assert_eq!(mind(&mut a).active, Some(BossSpecial::Stomp));
    let steered = pose(YOU, (900, 0), ground().1, (4, 1.0));
    let mut wire = wire_b.lock().unwrap();
    wire.events.push_back(ClientEvent::Datagram(steered));
    drop(wire);
    hear(&mut b, &wire_b, &[charge], &a);
    assert_eq!(mind(&mut b).active, Some(BossSpecial::Charge));
}
