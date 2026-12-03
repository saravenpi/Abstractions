//! Tests of the attack curves: a counter-move the other way first, a tremble while held, a strike
//! that speeds into contact, an overshoot of 5 to 15 percent that settles within one recovery, and a
//! feint that stops short.

use super::curve::tune::{FEINT, OVERSHOOT, TREMBLE};
use super::curve::{Spans, Swing, spring, swing};

/// Seconds between two samples.
const STEP: f32 = 0.001;

/// Returns the spans of a plain attack: 0.7 s of wind-up, `hold` held, 0.18 s of strike and
/// `recover` of recovery.
fn spans(hold: f32, recover: f32) -> Spans {
    Spans {
        wind: 0.7,
        hold,
        active: 0.18,
        recover,
        feint: false,
    }
}

/// Returns the swing of `spans` at every sample from `from` to `to` seconds, on the spring of a body
/// `length` metres long.
fn run(spans: Spans, (from, to): (f32, f32), length: f32) -> Vec<Swing> {
    let steps = ((to - from) / STEP) as usize;
    (0..=steps)
        .map(|i| swing(from + i as f32 * STEP, spans, spring(length)))
        .collect()
}

/// For bodies from 10 cm to 20 m and recoveries from the floor to two seconds, the part swings past
/// its strike pose by 5 to 15 percent of the strike and is home, exactly at rest, by the end of the
/// recovery.
#[test]
fn the_overshoot_passes_the_strike_and_settles() {
    for length in [0.1, 1.0, 4.0, 20.0] {
        for recover in [0.45, 1.0, 2.0] {
            let s = spans(0.0, recover);
            let contact = s.wind + s.active;
            let after = run(s, (contact, contact + recover), length);
            let most = after.iter().map(|w| w.thrown).fold(0.0, f32::max);
            assert!(
                (1.05..=1.15).contains(&most),
                "{length} m, {recover} s: overshoot {most}"
            );
            let end = swing(contact + recover, s, spring(length));
            assert!(end.thrown.abs() < 1e-6 && end.over.abs() < 1e-6, "{end:?}");
            let late = swing(contact + recover + 0.5, s, spring(length));
            assert_eq!(late.thrown, 0.0);
        }
    }
    assert!((0.05..=0.15).contains(&OVERSHOOT));
}

/// The wind-up starts by going the other way, a little, then loads to the full peak with no jump.
#[test]
fn the_wind_up_starts_with_a_counter_move() {
    let s = spans(0.0, 1.0);
    let wind = run(s, (0.0, s.wind), 1.0);
    let least = wind.iter().map(|w| w.load).fold(f32::INFINITY, f32::min);
    assert!(least < -0.05 && least > -0.25, "counter {least}");
    let first = wind
        .iter()
        .position(|w| w.load < 0.0)
        .expect("a counter-move");
    assert!(
        first as f32 * STEP < 0.2 * s.wind,
        "the counter-move comes first"
    );
    for pair in wind.windows(2) {
        assert!((pair[1].load - pair[0].load).abs() < 0.01);
        assert_eq!(pair[0].thrown, 0.0);
    }
    assert!((swing(s.wind, s, spring(1.0)).load - 1.0).abs() < 1e-5);
}

/// A held wind-up stays loaded, trembling within [`TREMBLE`], and throws nothing until its hold is
/// over; then the strike speeds up into contact.
#[test]
fn a_held_attack_trembles_then_strikes() {
    let s = spans(0.4, 1.0);
    let held = run(s, (s.wind, s.wind + s.hold - STEP), 1.0);
    let least = held.iter().map(|w| w.load).fold(f32::INFINITY, f32::min);
    assert!(least < 1.0 - 0.5 * TREMBLE.0 && least >= 1.0 - TREMBLE.0 - 1e-5);
    assert!(held.iter().all(|w| w.thrown == 0.0 && w.load <= 1.0 + 1e-6));
    let peak = s.wind + s.hold;
    let at = |k: f32| swing(peak + k * s.active, s, spring(1.0)).thrown;
    assert!(at(0.1) > 0.0);
    assert!(
        at(0.95) - at(0.85) > at(0.55) - at(0.45),
        "the strike speeds up"
    );
    assert!((at(1.0) - 1.0).abs() < 1e-4);
}

/// A feint winds up and holds as a real attack does, then throws only a share of the strike and comes
/// home: its part never reaches the strike pose.
#[test]
fn a_feint_stops_short() {
    let s = Spans {
        feint: true,
        active: 0.0,
        ..spans(0.3, 1.0)
    };
    let all = run(s, (0.0, s.wind + s.hold + s.recover + 0.2), 1.0);
    let most = all.iter().map(|w| w.thrown).fold(0.0, f32::max);
    assert!(most > 0.5 * FEINT.0, "the feint moves, {most}");
    assert!(
        most <= FEINT.0 * (1.0 + OVERSHOOT) + 1e-4,
        "the feint stops short, {most}"
    );
    assert_eq!(all.last().map(|w| w.thrown), Some(0.0));
}
