//! The voices follow the body and the blow: one species always sounds the same, a bigger animal
//! calls lower and louder with a sub under it, and pain grows with the weight of the blow.

use super::rig::{cry, grazer, render, rms};
use super::size::{depth, loud};
use super::tune::REF_KG;
use crate::audio::dsp::rand::Rand;
use crate::audio::throat::plan;
use crate::life::Rung;
use crate::life::signs::calls::{Cry, voice};

/// The same species gives the same voice and, played in a fresh pool, the same samples.
#[test]
fn one_species_always_sounds_the_same() {
    let one = grazer(4, 300.0, 2.0);
    assert_eq!(voice(&one, Rung::Skeletal), voice(&one, Rung::Skeletal));
    let (a, b) = (
        render(cry(&one, Cry::Pain, 2)),
        render(cry(&one, Cry::Pain, 2)),
    );
    assert_eq!(a, b);
    assert!(rms(&a) > 1e-3);
}

/// A big animal calls lower than a small one, louder beside it, and with a sub under its voice
/// that the small one has none of.
#[test]
fn bigger_animals_call_lower_and_louder() {
    let (small, huge) = (grazer(1, 5.0, 0.4), grazer(2, 3000.0, 6.0));
    let mut rand = Rand::new(5, 0);
    let a = plan(&cry(&small, Cry::Threat, 0), &mut rand);
    let b = plan(&cry(&huge, Cry::Threat, 0), &mut rand);
    assert!(b.hz < 0.5 * a.hz, "{} {}", b.hz, a.hz);
    assert!(b.gain > 1.5 * a.gain, "{} {}", b.gain, a.gain);
    assert!(
        b.heft.sub > 0.3 && a.heft.sub == 0.0,
        "{:?} {:?}",
        b.heft,
        a.heft
    );
    let (low, high) = (
        render(cry(&huge, Cry::Threat, 0)),
        render(cry(&small, Cry::Threat, 0)),
    );
    assert!(rms(&low) > 1.5 * rms(&high), "{} {}", rms(&low), rms(&high));
    assert!(loud(10_000.0) > 2.0 && loud(1.0) < 0.6 && (loud(REF_KG) - 1.0).abs() < 1e-6);
}

/// A crushing blow makes a louder, rougher, longer scream than a light one; pain buzzes and a
/// calm call does not; every push renders clean and within full scale.
#[test]
fn pain_follows_the_weight_of_the_blow() {
    let one = grazer(3, 120.0, 1.6);
    let mut rand = Rand::new(7, 0);
    let light = plan(&cry(&one, Cry::Pain, 1), &mut rand);
    let crushing = plan(&cry(&one, Cry::Pain, 3), &mut rand);
    assert!(
        crushing.gain > 1.3 * light.gain,
        "{} {}",
        crushing.gain,
        light.gain
    );
    assert!(crushing.notes[0].rough[0] > light.notes[0].rough[0] + 0.2);
    assert!(crushing.seconds() > 1.4 * light.seconds());
    assert!(crushing.heft.buzz.0 > light.heft.buzz.0 && light.heft.buzz.0 > 0.0);
    assert_eq!(depth(Cry::Contact, 0), 0.0);
    for force in 0..=3 {
        for kind in [Cry::Pain, Cry::Attack] {
            let sound = render(cry(&one, kind, force));
            let peak = sound.iter().fold(0.0_f32, |p, x| p.max(x.abs()));
            assert!(sound.iter().all(|x| x.is_finite()), "{kind:?} {force}");
            assert!(peak > 0.01 && peak < 0.9, "{kind:?} {force} peak {peak}");
        }
    }
}
