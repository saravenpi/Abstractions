//! The audio side: every recipe on every matter renders audible, bounded and click-free, the
//! biggest of each ends in time, a strike survives its packing, and a full bank drops layers.

use super::super::kind::{Kind, Matter};
use super::super::layers::layers;
use super::super::strike::Strike;
use super::super::tune::{BANK, LAYERS, SIZES};
use super::{RATE, render};
use crate::audio::cue::AudioCue;
use crate::audio::cues::Pool;
use crate::audio::spatial::Spot;

/// Returns the loudest strike of `kind` on `matter`: full level, crushing, of `size`.
fn loudest(kind: Kind, matter: Matter, size: f32) -> Strike {
    Strike {
        heft: 2,
        size,
        ..Strike::of(kind, matter, 1.0)
    }
}

/// Every recipe on every matter, at its loudest, is heard, stays under full scale and never clicks.
#[test]
fn every_kind_on_every_matter_renders() {
    for kind in Kind::ALL {
        for matter in Matter::ALL {
            let heard = render(loudest(kind, matter, 1.0), 0.8);
            assert!(heard.finite, "{kind:?} {matter:?}");
            assert!(
                heard.peak > 0.01 && heard.peak < 1.0,
                "{kind:?} {matter:?} {heard:?}"
            );
            assert!(heard.jump < 0.25, "{kind:?} {matter:?} {heard:?}");
        }
    }
}

/// The biggest body of every recipe is silent again within five seconds, and starts on silence.
#[test]
fn the_biggest_of_every_kind_ends() {
    for kind in Kind::ALL {
        let heard = render(loudest(kind, Matter::Soil, SIZES.1), 5.0);
        assert!(heard.finite && heard.peak < 1.0, "{kind:?} {heard:?}");
        assert!(!heard.busy, "{kind:?} still sounds after five seconds");
    }
}

/// A strike survives its packing: the names, the variant and the seed exactly, the level and the
/// size within a step.
#[test]
fn strikes_pack_and_unpack() {
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        let matter = Matter::ALL[i % Matter::ALL.len()];
        let strike = Strike {
            heft: (i % 3) as u8,
            size: 0.3 + 0.27 * i as f32,
            variant: (i % 4) as u8,
            seed: (i * 37 % 256) as u8,
            ..Strike::of(kind, matter, i as f32 / (Kind::ALL.len() - 1) as f32)
        };
        let back = Strike::unpack(strike.pack()).expect("packed");
        assert_eq!((back.kind, back.matter), (kind, matter));
        assert_eq!(
            (back.heft, back.variant, back.seed),
            (strike.heft, strike.variant, strike.seed)
        );
        assert!((back.level - strike.level).abs() <= 0.5 / 31.0 + 1e-6);
        assert!(
            (back.size / strike.size).log2().abs() <= 0.5 / 8.0 + 1e-4,
            "{strike:?}"
        );
        let cue = AudioCue::Strike(strike);
        assert_eq!(AudioCue::decode(cue.encode()), Some(AudioCue::Strike(back)));
    }
}

/// No recipe holds more than [`LAYERS`] layers, and each holds at least one.
#[test]
fn every_recipe_fits_its_layers() {
    for kind in Kind::ALL {
        for matter in Matter::ALL {
            let count = layers(&loudest(kind, matter, 1.0), 1.0).slice().len();
            assert!((1..=LAYERS).contains(&count), "{kind:?} {matter:?} {count}");
        }
    }
}

/// A flood of strikes never takes more than the bank: the layers that find no voice are dropped, the
/// blips of the interface keep theirs, and the output stays bounded.
#[test]
fn a_flood_stays_in_the_bank() {
    let mut pool = Pool::new(RATE);
    let free = pool.free();
    for _ in 0..12 {
        pool.play(
            AudioCue::Strike(loudest(Kind::Quake, Matter::Soil, 4.0)),
            &Spot::FLAT,
        );
    }
    assert_eq!(pool.free(), free);
    pool.play(AudioCue::UiMove, &Spot::FLAT);
    assert_eq!(pool.free(), free - 1);
    let peak = (0..(RATE as usize))
        .map(|_| pool.frame()[0].abs())
        .fold(0.0_f32, f32::max);
    assert!(peak.is_finite() && peak < 2.0 * BANK as f32, "{peak}");
}
