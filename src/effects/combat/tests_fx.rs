//! Tests of the slots of the effects: the pool never grows past its budget, every effect ends, the
//! flashes come under three a second, and the hitstop holds a flash at its peak.

use bevy::prelude::*;

use super::canvas::{Strip, VERTICES, fill};
use super::fx::{Fx, claim};
use super::look::Form;
use super::moves::{glint, parry};
use super::shape::View;
use super::tune::{FLASH_GAP, SLOTS};

/// Flashes come at most three a second.
const _: () = assert!(FLASH_GAP >= 1.0 / 3.0);

/// A spot and an axis to start effects at.
const HERE: (Vec3, Vec3) = (Vec3::ZERO, Vec3::Y);

/// Returns the number of flashes alive in `fx`.
fn flashes(fx: &Fx) -> usize {
    let flash = |e: &&super::fx::Effect| e.spec.form == Form::Flash;
    fx.slots.iter().flatten().filter(flash).count()
}

/// However many effects start, no more than the slots live, and the canvas keeps its size.
#[test]
fn the_pool_never_exceeds_its_budget() {
    let mut fx = Fx::default();
    for _ in 0..200 {
        fx.place(parry(), HERE, None);
        fx.step(0.01, false);
    }
    assert!(fx.live() <= SLOTS);
    let view = View {
        eye: Vec3::Z * 5.0,
        right: Vec3::X,
        up: Vec3::Y,
        ahead: Vec3::NEG_Z,
    };
    let mut strip = Strip::default();
    fill(&fx, &view, &mut strip);
    fill(&fx, &view, &mut strip);
    assert_eq!(strip.positions.len(), VERTICES);
    assert_eq!(strip.colours.len(), VERTICES);
}

/// Every effect ends within its life, and its slot is free again.
#[test]
fn effects_end() {
    let mut fx = Fx::default();
    fx.place(parry(), HERE, None);
    fx.place(glint(false), HERE, None);
    assert!(fx.live() >= 3);
    for _ in 0..60 {
        fx.step(1.0 / 60.0, false);
    }
    assert_eq!(fx.live(), 0);
}

/// Two flashes closer than the gap make one; after the gap a new one may come.
#[test]
fn flashes_come_under_three_a_second() {
    let mut fx = Fx::default();
    fx.place(parry(), HERE, None);
    fx.place(parry(), HERE, None);
    assert_eq!(flashes(&fx), 1);
    fx.step(FLASH_GAP, false);
    fx.place(parry(), HERE, None);
    assert_eq!(flashes(&fx), 1);
}

/// While the hitstop freezes, a flash holds and the other marks go on.
#[test]
fn the_hitstop_holds_the_flash() {
    let mut fx = Fx::default();
    fx.place(parry(), HERE, None);
    fx.step(1.0, true);
    assert_eq!(flashes(&fx), 1);
    assert_eq!(fx.live(), 1);
    fx.step(1.0, false);
    assert_eq!(fx.live(), 0);
}

/// A new effect takes a free slot first, else the one nearest its end.
#[test]
fn a_new_effect_takes_the_oldest_slot() {
    let mut fx = Fx::default();
    assert_eq!(claim(&fx.slots), 0);
    for _ in 0..SLOTS {
        fx.place(glint(false), HERE, None);
    }
    if let Some(effect) = fx.slots[5].as_mut() {
        effect.age = 0.3;
    }
    assert_eq!(claim(&fx.slots), 5);
}
