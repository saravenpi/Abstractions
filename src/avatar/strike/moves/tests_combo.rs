//! Tests of the combos: a click inside the chain window starts the next blow of the string from the
//! other side, a click after it waits for the string to end, and an early click is kept.

use super::super::act::{Act, Ask, Strike};
use super::super::dir::Dir;
use super::super::held::Held;
use super::super::stage::blade;
use super::stage::{FRAME, click, run, tick};
use super::{Kind, timed};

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
