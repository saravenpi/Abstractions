//! The voices carry and stay in the band: a call keeps its size and force across the threads, a
//! giant carries farther, every call fades and dulls with distance, and the layers never leave the
//! band speakers play.

use bevy::prelude::*;

use super::far;
use super::layers::{Layers, deep};
use super::rig::{RATE, cry, grazer};
use super::tune::{FAR_KG, REF_KG, SCREECH, SCREECH_TOP, SUB_FLOOR};
use crate::audio::cue::AudioCue;
use crate::audio::spatial::{Between, Listener, Origin, spot};
use crate::life::signs::calls::Cry;

/// A call crosses to the audio thread with its mass within a quarter of an octave and its force
/// and cry whole.
#[test]
fn calls_carry_their_size_and_force() {
    for (kg, force, kind) in [
        (0.02, 1, Cry::Pain),
        (50.0, 0, Cry::Attack),
        (8000.0, 3, Cry::Pain),
    ] {
        let sent = cry(&grazer(5, kg, 1.0), kind, force);
        let Some(AudioCue::Call(got)) = AudioCue::decode(AudioCue::Call(sent).encode()) else {
            panic!("the call did not come back");
        };
        assert!(
            (got.mass / kg).log2().abs() <= 0.26,
            "{kg} kg came back {}",
            got.mass
        );
        assert_eq!((got.force, got.cry), (force, kind));
    }
}

/// An animal over a tonne is heard past the earshot; the same call is quieter and duller far off;
/// a giant's call, with the reach its size gives it, arrives louder from 300 metres than a small
/// animal's.
#[test]
fn giants_carry_and_every_call_fades() {
    assert_eq!(far(REF_KG), 1.0);
    assert!(far(10.0 * FAR_KG) > 2.0);
    let ear = Listener::default();
    let heard = |metres: f32, kg: f32| {
        let reach = 0.1 * 12.0 * kg.cbrt();
        spot(
            &ear,
            Origin::At(Vec3::NEG_Z * metres, reach),
            Between::default(),
        )
    };
    let (near, far_off) = (heard(30.0, 500.0), heard(300.0, 500.0));
    assert!(far_off.air < 0.2 * near.air && far_off.corner < near.corner);
    assert!(heard(300.0, 8000.0).air > 4.0 * heard(300.0, 5.0).air);
}

/// The sub stays where speakers play it, and the screech of a high whistle is held back so no
/// sideband folds over the top of the band.
#[test]
fn layers_stay_in_the_band() {
    assert_eq!(deep(200.0), 100.0);
    assert_eq!(deep(60.0), 60.0);
    assert!(deep(45.0) >= SUB_FLOOR);
    let mut layers = Layers::default();
    for hz in [400.0, 4000.0, 9000.0] {
        let step = SCREECH.1 * hz;
        let room = ((SCREECH_TOP * RATE - hz) / step - 1.0).max(0.0);
        let most = (0..2000).fold(0.0_f32, |m, _| {
            m.max(layers.bend(hz, SCREECH.0, RATE).abs())
        });
        assert!(
            most <= 1.01 * room.min(SCREECH.0) / std::f32::consts::TAU + 1e-6,
            "{hz} Hz bent {most}"
        );
    }
}
