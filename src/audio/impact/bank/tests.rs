//! Tests of the bank: a full bank lets its quietest voice go for a louder layer and drops a quieter
//! one, footfalls hold no more than their share, and a far sound holds no voice while it travels.

use super::super::tune::{BANK, FOOT_VOICES};
use super::Bank;
use super::wait::Wait;
use crate::audio::cues::sounds::tone;
use crate::audio::spatial::Spot;

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Returns a long steady layer heard at `air`, a footfall or not, due now.
fn layer(air: f32, foot: bool) -> Wait {
    Wait {
        blip: tone(300.0, 300.0, 2.0, 0.0, 0.2),
        spot: Spot { air, ..Spot::FLAT },
        wait: 0.0,
        foot,
    }
}

/// Renders `samples` frames of `bank`.
fn run(bank: &mut Bank, samples: usize) {
    for _ in 0..samples {
        bank.frame();
    }
}

/// Returns how many sounding voices are heard at `air`.
fn sounding(bank: &Bank, air: f32) -> usize {
    (0..BANK)
        .filter(|i| !bank.voices[*i].idle() && bank.held[*i].heard == air)
        .count()
}

/// Returns a bank whose every voice sounds, half of them heard at `quiet` and half at `loud`.
fn full(quiet: f32, loud: f32) -> Bank {
    let mut bank = Bank::new(RATE);
    for i in 0..BANK {
        bank.enqueue(layer(if i % 2 == 0 { quiet } else { loud }, false));
    }
    bank.look();
    assert_eq!(bank.free(), 0);
    bank
}

/// A louder layer takes the voice the ears hear least, after a short fade; the others keep theirs.
#[test]
fn a_full_bank_lets_the_quietest_go() {
    let mut bank = full(0.01, 0.1);
    bank.enqueue(layer(1.0, false));
    bank.look();
    run(&mut bank, 600);
    assert_eq!(sounding(&bank, 1.0), 1);
    assert_eq!(sounding(&bank, 0.1), BANK / 2);
    assert_eq!(sounding(&bank, 0.01), BANK / 2 - 1);
}

/// A layer quieter than every voice of a full bank is dropped and takes nothing.
#[test]
fn a_quieter_layer_takes_nothing() {
    let mut bank = full(0.1, 0.2);
    bank.enqueue(layer(0.01, false));
    bank.look();
    run(&mut bank, 600);
    assert_eq!(sounding(&bank, 0.1) + sounding(&bank, 0.2), BANK);
    assert!(bank.waiting.iter().all(Option::is_none));
}

/// Footfalls hold no more than their share of the voices, and leave the rest free for the others.
#[test]
fn footfalls_keep_to_their_share() {
    let mut bank = Bank::new(RATE);
    for _ in 0..2 * FOOT_VOICES {
        bank.enqueue(layer(0.5, true));
    }
    bank.look();
    run(&mut bank, 600);
    assert_eq!(bank.free(), BANK - FOOT_VOICES);
    bank.enqueue(layer(0.05, false));
    bank.look();
    assert_eq!(bank.free(), BANK - FOOT_VOICES - 1);
}

/// A sound half a second away holds no voice while it travels, and takes one when it arrives.
#[test]
fn a_far_sound_holds_no_voice_on_its_way() {
    let mut bank = Bank::new(RATE);
    bank.enqueue(Wait {
        wait: 0.5 * RATE,
        ..layer(0.5, false)
    });
    bank.look();
    run(&mut bank, (0.4 * RATE) as usize);
    assert_eq!(bank.free(), BANK);
    run(&mut bank, (0.1 * RATE) as usize);
    assert_eq!(bank.free(), BANK - 1);
}
