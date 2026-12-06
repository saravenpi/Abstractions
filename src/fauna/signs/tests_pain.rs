//! Tests of the cries of pain: an animal cries once for a blow, not once a frame nor once a pellet,
//! by the weight of the blow, cries again for a later blow, and makes no cry for a blow that kills
//! it or meets a guard.

use bevy::prelude::*;

use super::pain::{bark, force, pain};
use super::tune::SORE;
use crate::audio::{AudioCue, Sound};
use crate::combat::{Blow, Hit, Phase, Swing, Weight};
use crate::fauna::Dead;
use crate::fauna::beast::Beast;
use crate::fauna::stage::run;
use crate::life::signs::calls::Cry;

/// The force of every cry of pain sent so far, and how many barks of attack.
#[derive(Resource, Default)]
struct Pains(Vec<u8>, usize);

/// Keeps the force of each cry of pain sent, and counts the barks.
fn count(mut sounds: MessageReader<Sound>, mut pains: ResMut<Pains>) {
    for sound in sounds.read() {
        match sound.cue {
            AudioCue::Call(call) if call.cry == Cry::Pain => pains.0.push(call.force),
            AudioCue::Call(call) if call.cry == Cry::Attack => pains.1 += 1,
            _ => {}
        }
    }
}

/// Returns a blow of `weight` on `on` that neither kills nor meets a guard.
fn blow(on: Entity, weight: Weight) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow: Blow::Slash,
        weight,
        joules: 50.0,
        guarded: false,
        broke: false,
        killed: false,
    }
}

/// Returns the signs stage with the cries of pain counted, run until animals are drawn, and one of
/// them, if any.
fn staged() -> (App, Option<Entity>) {
    let (mut app, _) = super::stage::app(true);
    app.add_message::<Hit>()
        .add_message::<Swing>()
        .init_resource::<Pains>()
        .add_systems(Update, (pain, bark, count).chain());
    run(&mut app, 5.0, 0.25);
    let world = app.world_mut();
    let mut beasts = world.query_filtered::<Entity, (With<Beast>, Without<Dead>)>();
    let one = beasts.iter(world).next();
    (app, one)
}

/// Writes `hits`, runs one frame of the game and returns the force of every cry of pain so far.
fn strike(app: &mut App, hits: &[Hit]) -> Vec<u8> {
    for hit in hits {
        app.world_mut().write_message(*hit);
    }
    run(app, 0.05, 0.05);
    app.world().resource::<Pains>().0.clone()
}

/// Three pellets in one frame and a blow the next frame make one cry, pushed as hard as the first
/// blow; a blow after [`SORE`] seconds makes another; a killing or guarded blow makes none.
#[test]
fn a_hurt_animal_cries_once_per_blow() {
    let (mut app, Some(one)) = staged() else {
        panic!("no animal was drawn on the living home planet");
    };
    let heavy = blow(one, Weight::Heavy);
    strike(&mut app, &[heavy; 3]);
    let first = strike(&mut app, &[blow(one, Weight::Light)]);
    assert_eq!(first, vec![force(Weight::Heavy)]);
    run(&mut app, SORE + 0.1, 0.05);
    let second = strike(&mut app, &[blow(one, Weight::Crushing)]);
    assert_eq!(second, vec![2, 3]);
    run(&mut app, SORE + 0.1, 0.05);
    let killing = Hit {
        killed: true,
        ..heavy
    };
    let guarded = Hit {
        guarded: true,
        ..heavy
    };
    assert_eq!(strike(&mut app, &[killing, guarded]).len(), 2);
}

/// A light, a heavy and a crushing blow push a cry ever harder.
#[test]
fn heavier_blows_push_harder() {
    let forces = [Weight::Light, Weight::Heavy, Weight::Crushing].map(force);
    assert!(forces.windows(2).all(|w| w[0] < w[1]));
}

/// Returns the phase `phase` of a light attack by `by`.
fn swing(by: Entity, phase: Phase) -> Swing {
    Swing {
        by,
        move_id: 0,
        phase,
        heavy: false,
        parryable: true,
    }
}

/// The three chained blows of one combo, each winding up straight after the blow before, bark once;
/// the next attack, after the recovery, barks again however soon it comes.
#[test]
fn every_attack_barks_and_a_combo_once() {
    let (mut app, Some(one)) = staged() else {
        panic!("no animal was drawn on the living home planet");
    };
    let combo = [Phase::Windup, Phase::Active].repeat(3);
    for phase in combo.into_iter().chain([Phase::Recover, Phase::Windup]) {
        app.world_mut().write_message(swing(one, phase));
        run(&mut app, 0.1, 0.05);
    }
    assert_eq!(app.world().resource::<Pains>().1, 2);
}
