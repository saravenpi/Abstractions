//! Tests of a turn of the head: a listener turned round hears left and right swapped, a playing sound
//! keeps its place in the world while the head turns, and its gains glide there with no step, while a
//! held or flat sound does not move at all.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::ear::Ear;
use super::listen::Listener;
use super::spot::{Between, Origin, Spot, spot};

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Returns how a listener turned by `turn` hears a source 10 metres to the right of the world.
fn heard(turn: Quat) -> Spot {
    let ears = Listener {
        turn,
        ..Listener::default()
    };
    spot(&ears, Origin::At(Vec3::X * 10.0, 10.0), Between::default())
}

/// Returns the energy of each ear over `frames` frames of steady noise-free tone through `ear`.
fn energy(ear: &mut Ear, frames: usize) -> [f32; 2] {
    let mut sum = [0.0; 2];
    for i in 0..frames {
        let x = (i as f32 * 0.05).sin();
        let [left, right] = ear.frame(x, 0.0);
        sum = [sum[0] + left * left, sum[1] + right * right];
    }
    sum
}

/// Turning the listener half round swaps the ears: a source on the right of the world is heard on
/// the left, behind, and the far ear hears it later.
#[test]
fn turning_round_swaps_the_ears() {
    let ahead = heard(Quat::IDENTITY);
    let round = heard(Quat::from_rotation_y(PI));
    assert!(
        ahead.side > 0.99 && round.side < -0.99,
        "{ahead:?} {round:?}"
    );
    let (mut right, mut left) = (Ear::new(1.0), Ear::new(1.0));
    right.place(&ahead, RATE);
    left.place(&round, RATE);
    let (a, b) = (energy(&mut right, 4800), energy(&mut left, 4800));
    assert!(a[1] > 3.0 * a[0] && b[0] > 3.0 * b[1], "{a:?} {b:?}");
}

/// A sound placed on the right moves to the left ear when the head turns half round while it
/// plays: it stays where it is in the world.
#[test]
fn a_playing_sound_keeps_its_place_as_the_head_turns() {
    let mut ear = Ear::new(1.0);
    ear.place(&heard(Quat::IDENTITY), RATE);
    let before = energy(&mut ear, 4800);
    ear.turn(Quat::from_rotation_y(PI), RATE);
    energy(&mut ear, 4800);
    let after = energy(&mut ear, 4800);
    assert!(before[1] > 3.0 * before[0], "{before:?}");
    assert!(after[0] > 3.0 * after[1], "{after:?}");
}

/// The gains glide to a turn of the head: a steady sound never steps from one sample to the next
/// by more than a hundredth of full scale, where a jump of the pan would step by three quarters.
#[test]
fn a_turn_of_the_head_never_steps_the_level() {
    let mut ear = Ear::new(1.0);
    ear.place(&heard(Quat::IDENTITY), RATE);
    let mut last = [0.0; 2];
    for _ in 0..512 {
        last = ear.frame(1.0, 0.0);
    }
    ear.turn(Quat::from_rotation_y(PI), RATE);
    let mut most: f32 = 0.0;
    for _ in 0..4800 {
        let now = ear.frame(1.0, 0.0);
        most = most
            .max((now[0] - last[0]).abs())
            .max((now[1] - last[1]).abs());
        last = now;
    }
    assert!(most < 0.01, "a step of {most}");
}

/// A sound the body holds and a flat sound stay where they are when the head turns: an ear turned
/// half round renders exactly what an ear left alone renders, sample for sample.
#[test]
fn held_and_flat_sounds_do_not_turn() {
    let ears = Listener::default();
    let held = spot(&ears, Origin::Held(Vec3::X, 1.0, 0.5), Between::default());
    for placed in [held, Spot::FLAT] {
        let (mut turned, mut still) = (Ear::new(1.0), Ear::new(1.0));
        turned.place(&placed, RATE);
        still.place(&placed, RATE);
        for i in 0..4800 {
            if i == 480 {
                turned.turn(Quat::from_rotation_y(PI), RATE);
            }
            let x = (i as f32 * 0.05).sin();
            assert_eq!(turned.frame(x, x), still.frame(x, x), "sample {i}");
        }
    }
}
