//! Tests of the body sounds: the pump is silent above the critical health and beats louder and
//! faster toward 0, and the hum of the repair station plays only while it works.

use super::{Vitals, VitalsCtl, danger};

/// Sample rate of the tests, in hertz.
const RATE: f32 = 48_000.0;

/// Renders `seconds` of the body voices following `ctl`, and returns the root mean square level
/// and the number of beats: rises of the level through a third of its peak.
fn hear(ctl: VitalsCtl, seconds: f32) -> (f32, usize) {
    let mut voices = Vitals::new(RATE);
    let samples: Vec<f32> = (0..(seconds * RATE) as usize)
        .map(|_| voices.frame(&ctl))
        .collect();
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
    let peak = samples.iter().fold(0.0_f32, |top, s| top.max(s.abs()));
    let window = (RATE * 0.01) as usize;
    let loud: Vec<bool> = samples
        .chunks(window)
        .map(|chunk| chunk.iter().any(|s| s.abs() > peak / 3.0))
        .collect();
    let rises = loud.windows(2).filter(|pair| !pair[0] && pair[1]).count();
    (rms, rises + usize::from(loud.first() == Some(&true)))
}

/// Returns the controls of a robot at `health`, mended or not.
fn at(health: f32, mending: bool) -> VitalsCtl {
    VitalsCtl {
        health,
        mending: f32::from(u8::from(mending)),
    }
}

/// A robot over a quarter hears nothing of its body; a fallen one hears its power go down once,
/// then nothing.
#[test]
fn the_pump_is_silent_above_critical() {
    assert_eq!(hear(at(1.0, false), 2.0).0, 0.0);
    assert_eq!(hear(at(0.3, false), 2.0).0, 0.0);
    let mut fallen = Vitals::new(RATE);
    let tail: Vec<f32> = (0..(2.0 * RATE) as usize)
        .map(|_| fallen.frame(&at(0.0, false)))
        .collect();
    assert!(tail[..RATE as usize].iter().any(|s| s.abs() > 0.01));
    assert!(tail[(1.5 * RATE) as usize..].iter().all(|s| *s == 0.0));
    assert_eq!(danger(0.25), 0.0);
    assert_eq!(danger(0.0), 1.0);
}

/// Under a quarter the pump beats twice each period; nearer 0 it is louder and beats faster.
#[test]
fn the_pump_beats_louder_and_faster_toward_zero() {
    let (soft, slow) = hear(at(0.2, false), 5.2);
    let (hard, fast) = hear(at(0.05, false), 5.2);
    assert!(soft > 0.005, "{soft}");
    assert!(hard > soft * 1.5, "{hard} against {soft}");
    assert!(fast > slow, "{fast} beats against {slow}");
    assert!((6..=10).contains(&slow), "{slow} beats in 5.2 s");
}

/// The hum plays while the station works and swells in, and rises in pitch with the health it
/// gives back; a whole robot not mended is silent.
#[test]
fn the_hum_plays_while_the_station_works() {
    let (low, _) = hear(at(0.5, true), 1.0);
    assert!(low > 0.01, "{low}");
    let (none, _) = hear(at(0.5, false), 1.0);
    assert_eq!(none, 0.0);
    let crossings = |health: f32| {
        let mut voices = Vitals::new(RATE);
        let samples: Vec<f32> = (0..RATE as usize)
            .map(|_| voices.frame(&at(health, true)))
            .collect();
        samples
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count()
    };
    assert!(crossings(0.9) > crossings(0.3));
}

/// When the station stops on a whole robot a chime rings over the fading hum, then all dies;
/// stopped on a half mended one, only the hum fades.
#[test]
fn a_finished_repair_chimes() {
    let ring = |health: f32| {
        let mut voices = Vitals::new(RATE);
        (0..(RATE * 0.5) as usize).for_each(|_| {
            voices.frame(&at(health, true));
        });
        let tail: Vec<f32> = (0..(RATE * 3.0) as usize)
            .map(|_| voices.frame(&at(health, false)))
            .collect();
        let early = tail[(0.3 * RATE) as usize..(0.6 * RATE) as usize].iter();
        let late = tail[(2.5 * RATE) as usize..].iter();
        (
            early.fold(0.0_f32, |m, s| m.max(s.abs())),
            late.fold(0.0_f32, |m, s| m.max(s.abs())),
        )
    };
    let (rings, dies) = ring(1.0);
    let (hum, _) = ring(0.6);
    assert!(rings > hum + 0.03, "{rings} against the fading hum {hum}");
    assert_eq!(dies, 0.0);
}
