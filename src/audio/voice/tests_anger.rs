//! Tests of the calm and the angry voice: a big hunter roars in layers, deeper and brighter than it
//! calls at rest, a big animal draws breath before it roars and blows it out after, and small grazers
//! stay soft.

use super::rig::{RATE, cry, grazer, hunter, render, rms};
use crate::audio::dsp::filter::Svf;
use crate::audio::dsp::rand::Rand;
use crate::audio::throat::plan;
use crate::life::signs::calls::Cry;

/// Returns the root mean square of `sound` under `low` hertz and over `high` hertz, each through
/// two filters in a row.
fn ends(sound: &[f32], low: f32, high: f32) -> (f32, f32) {
    let tuned = |hz: f32| {
        let mut filter = Svf::default();
        filter.tune(hz, 0.707, RATE);
        filter
    };
    let [mut a, mut b, mut c, mut d] = [tuned(low), tuned(low), tuned(high), tuned(high)];
    let under: Vec<f32> = sound.iter().map(|x| b.low(a.low(*x))).collect();
    let over: Vec<f32> = sound
        .iter()
        .map(|x| {
            let once = x - c.low(*x);
            once - d.low(once)
        })
        .collect();
    (rms(&under), rms(&over))
}

/// The threat of a 500 kilogram hunter has a scream, more grit and a stronger sub than its calm
/// call, through lower formants, and more energy under 150 Hz and over 2 kHz, the highs a larger
/// share of it.
#[test]
fn an_angry_hunter_roars_in_layers() {
    let big = hunter(6, 500.0, 2.8);
    let mut rand = Rand::new(3, 0);
    let calm = plan(&cry(&big, Cry::Contact, 0), &mut rand);
    let angry = plan(&cry(&big, Cry::Threat, 0), &mut rand);
    assert!(angry.heft.scream > 0.3 && calm.heft.scream == 0.0);
    assert!(angry.heft.grit > calm.heft.grit && angry.heft.sub > calm.heft.sub);
    assert!(angry.formants[0] < 0.8 * calm.formants[0]);
    let quiet = render(cry(&big, Cry::Contact, 0));
    let loud = render(cry(&big, Cry::Threat, 0));
    let ((calm_low, calm_high), (angry_low, angry_high)) =
        (ends(&quiet, 150.0, 2000.0), ends(&loud, 150.0, 2000.0));
    assert!(angry_low > calm_low, "{angry_low} {calm_low}");
    assert!(angry_high > calm_high, "{angry_high} {calm_high}");
    let share = |high: f32, sound: &[f32]| high / rms(sound).max(1e-9);
    assert!(
        share(angry_high, &loud) > share(calm_high, &quiet),
        "{} {}",
        share(angry_high, &loud),
        share(calm_high, &quiet)
    );
}

/// A 5 kilogram grazer has no scream and no sub in its calm call nor in its threat, no grit at rest,
/// and snorts rather than draws breath; a 400 kilogram grazer draws breath before it roars and
/// blows it out after.
#[test]
fn small_grazers_stay_soft() {
    let mut rand = Rand::new(4, 0);
    let small = grazer(1, 5.0, 0.4);
    for kind in [Cry::Contact, Cry::Threat] {
        let call = plan(&cry(&small, kind, 0), &mut rand);
        assert_eq!((call.heft.scream, call.heft.sub), (0.0, 0.0), "{kind:?}");
    }
    assert_eq!(
        plan(&cry(&small, Cry::Contact, 0), &mut rand).heft.grit,
        0.0
    );
    let snort = plan(&cry(&small, Cry::Threat, 0), &mut rand).notes[0];
    assert!(!snort.voiced && !snort.inhale, "{snort:?}");
    let big = plan(&cry(&grazer(2, 400.0, 2.4), Cry::Threat, 0), &mut rand);
    let (first, last) = (big.notes[0], big.notes[big.count - 1]);
    assert!(first.inhale && !first.voiced, "{:?}", big.notes);
    assert!(!last.voiced && !last.inhale, "{:?}", big.notes);
}
