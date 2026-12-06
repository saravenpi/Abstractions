//! Tests of the combos: a click inside the chain window starts the next blow of the string from the
//! other side, a click after it waits for the string to end, an early click is kept for a moment,
//! a dodge drops it, and a blow asked from below at a low target comes down onto it.

use bevy::prelude::*;

use super::super::act::{Act, Ask, Strike};
use super::super::deflect::dodged;
use super::super::dir::Dir;
use super::super::held::Held;
use super::super::stage::{blade, spear};
use super::stage::{FRAME, click, run, tick};
use super::tune::BUFFER;
use super::{Chain, Kind, timed};

/// Clicks once and lets the blow run to its recovery.
fn to_recovery(strike: &mut Strike, held: &Held, dir: Dir) {
    tick(strike, held, &click(dir));
    let timing = timed(strike, held);
    let rest = Ask::default();
    run(
        strike,
        held,
        &rest,
        timing.windup + timing.swing + 2.0 * FRAME,
    );
    assert!(matches!(strike.act, Act::Recover(_)), "{:?}", strike.act);
}

/// A click inside the chain window starts the second blow from the other side, and the third after
/// it.
#[test]
fn a_click_in_the_window_chains() {
    let (held, mut strike) = (blade(), Strike::default());
    to_recovery(&mut strike, &held, Dir::Right);
    assert_eq!((strike.chain.kind, strike.dir), (Kind::Light1, Dir::Right));
    tick(&mut strike, &held, &click(Dir::Right));
    assert_eq!(strike.act, Act::Windup(0.0));
    assert_eq!((strike.chain.kind, strike.dir), (Kind::Light2, Dir::Left));
    let timing = timed(&strike, &held);
    let rest = Ask::default();
    run(
        &mut strike,
        &held,
        &rest,
        timing.windup + timing.swing + 2.0 * FRAME,
    );
    tick(&mut strike, &held, &click(Dir::Right));
    assert_eq!(strike.chain.kind, Kind::Light3);
}

/// A click after the chain window does not cut the recovery: it is kept, and starts the string anew
/// once the hands are ready.
#[test]
fn a_late_click_waits_for_the_end() {
    let (held, mut strike) = (blade(), Strike::default());
    to_recovery(&mut strike, &held, Dir::Right);
    let timing = timed(&strike, &held);
    run(&mut strike, &held, &Ask::default(), timing.chain + FRAME);
    tick(&mut strike, &held, &click(Dir::Up));
    assert!(matches!(strike.act, Act::Recover(_)), "{:?}", strike.act);
    assert!(strike.chain.buffered);
    for _ in 0..120 {
        if matches!(strike.act, Act::Recover(_)) {
            tick(&mut strike, &held, &Ask::default());
        }
    }
    assert_eq!(strike.act, Act::Ready);
    tick(&mut strike, &held, &Ask::default());
    let started = (strike.act, strike.chain.kind, strike.chain.buffered);
    assert_eq!(started, (Act::Windup(0.0), Kind::Light1, false));
}

/// A click during the swing is kept and starts the next blow as soon as the recovery begins.
#[test]
fn an_early_click_is_kept() {
    let (held, mut strike) = (blade(), Strike::default());
    tick(&mut strike, &held, &click(Dir::Right));
    let timing = timed(&strike, &held);
    run(&mut strike, &held, &Ask::default(), timing.windup + FRAME);
    assert!(matches!(strike.act, Act::Swing(_)));
    tick(&mut strike, &held, &click(Dir::Right));
    run(
        &mut strike,
        &held,
        &Ask::default(),
        timing.swing + 2.0 * FRAME,
    );
    assert_eq!(strike.chain.kind, Kind::Light2);
}

/// A kept click lasts [`BUFFER`] seconds: a beat early it still chains, long before it is dropped.
#[test]
fn the_buffer_expires() {
    let mut chain = Chain::default();
    chain.keep(true, true, FRAME);
    let mut waited = 0.0;
    while waited + FRAME < BUFFER {
        chain.keep(false, true, FRAME);
        waited += FRAME;
    }
    assert!(chain.buffered, "{waited}");
    chain.keep(false, true, 2.0 * FRAME);
    assert!(!chain.buffered);
    chain.keep(true, false, FRAME);
    assert!(!chain.buffered, "a guard drops the click");
}

/// A dodge drops the kept click and breaks off the blow winding up, so nothing swings out of it.
#[test]
fn a_dodge_drops_the_kept_click() {
    let (held, mut strike) = (blade(), Strike::default());
    tick(&mut strike, &held, &click(Dir::Right));
    tick(&mut strike, &held, &click(Dir::Right));
    assert!(matches!(strike.act, Act::Windup(_)) && strike.chain.buffered);
    dodged(&mut strike);
    assert_eq!(strike.act, Act::Ready);
    assert!(!strike.chain.buffered);
    tick(&mut strike, &held, &Ask::default());
    assert_eq!(strike.act, Act::Ready);
}

/// A blow the mouse asks from below, as it does while the camera looks down, comes overhead onto a
/// target at the feet, and stays rising at a target at the chest.
#[test]
fn a_blow_at_the_feet_comes_down() {
    for (aim, side) in [
        (Vec3::new(0.0, -0.8, -0.6), Dir::Up),
        (Vec3::new(0.0, 0.3, -0.7), Dir::Down),
    ] {
        let (held, mut strike) = (blade(), Strike::default());
        strike.aim = Some(aim);
        tick(&mut strike, &held, &click(Dir::Down));
        assert_eq!(strike.act, Act::Windup(0.0));
        assert_eq!(strike.dir, side, "{aim}");
    }
}

/// A slash asked from the side at a target at the feet comes overhead, down onto it; one at the
/// knees stays on its side, and a spear thrust at the feet stays a thrust from its side.
#[test]
fn a_slash_at_the_feet_comes_overhead() {
    for (held, aim, side) in [
        (blade(), Vec3::new(0.0, -0.85, -0.55), Dir::Up),
        (blade(), Vec3::new(0.0, -0.3, -0.7), Dir::Right),
        (spear(), Vec3::new(0.0, -0.85, -1.5), Dir::Right),
    ] {
        let mut strike = Strike {
            aim: Some(aim),
            ..default()
        };
        tick(&mut strike, &held, &click(Dir::Right));
        assert_eq!(strike.act, Act::Windup(0.0));
        assert_eq!(strike.dir, side, "{aim}");
    }
}
