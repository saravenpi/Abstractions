//! The offline renderer of mining: every blow of a pick and of bare hands, each stage of a crack,
//! every break, a refused blow, a tool too soft and a piece taken into the pack. Each event plays
//! three takes with seeds of their own through the real mixer alone, with no world around it, and
//! each take is written as a WAV file beside the takes of the ship.
//!
//! It runs only when `SHIP_AUDIO_DIR` names the folder to write to:
//! `SHIP_AUDIO_DIR=/tmp/ship-audio cargo test --features dev --lib -- audio::tests::render_mining --nocapture`.

use std::path::Path;

use bevy::prelude::*;

use super::render::write;
use super::{frames, mixer};
use crate::audio::Outer;
use crate::audio::cue::AudioCue;
use crate::audio::dsp::limit::CEILING;
use crate::audio::impact::{Kind, Matter, Strike, Stroke, hew};
use crate::audio::scene::AudioScene;
use crate::audio::spatial::Spot;
use crate::craft::matter::Mineral;
use crate::craft::pack::Hewn;
use crate::craft::pack::mode::DigMode;

/// Takes of each event, each with a seed of its own.
const TAKES: u8 = 3;

/// Second the blow lands in each take.
const LANDS: f32 = 0.05;

/// Seconds of each take: the longest break has long settled by then.
const SECONDS: f32 = 2.0;

/// A blow of a tier 2 pick, freeform, on a loose rock, before the crack begins.
const PICK: Stroke = Stroke {
    tier: 2,
    hands: false,
    stage: 0,
    dig: DigMode::Free,
    node: false,
};

/// Bare hands.
const HANDS: Stroke = Stroke {
    tier: 0,
    hands: true,
    ..PICK
};

/// One event made of a blow: its name, the stone, what the blow met, whether it broke, and how it
/// was struck.
type Blow = (&'static str, Mineral, Outer, bool, Stroke);

/// Every event made of a blow.
const BLOWS: [Blow; 20] = [
    ("blow-soil", Mineral::Basalt, Outer::Soil, false, PICK),
    ("blow-stone", Mineral::Basalt, Outer::Stone, false, PICK),
    ("blow-soft-ore", Mineral::Copper, Outer::Stone, false, PICK),
    (
        "blow-hard-ore",
        Mineral::Ironstone,
        Outer::Stone,
        false,
        PICK,
    ),
    ("blow-crystal", Mineral::Quartz, Outer::Crystal, false, PICK),
    (
        "blow-cave-node",
        Mineral::Copper,
        Outer::Stone,
        false,
        Stroke { node: true, ..PICK },
    ),
    (
        "crack-stage-1",
        Mineral::Flint,
        Outer::Stone,
        false,
        Stroke { stage: 1, ..PICK },
    ),
    (
        "crack-stage-2",
        Mineral::Flint,
        Outer::Stone,
        false,
        Stroke { stage: 2, ..PICK },
    ),
    (
        "crack-stage-3",
        Mineral::Flint,
        Outer::Stone,
        false,
        Stroke { stage: 3, ..PICK },
    ),
    (
        "crack-soil",
        Mineral::Basalt,
        Outer::Soil,
        false,
        Stroke { stage: 2, ..PICK },
    ),
    ("break-soil", Mineral::Basalt, Outer::Soil, true, PICK),
    ("break-stone", Mineral::Basalt, Outer::Stone, true, PICK),
    ("break-soft-ore", Mineral::Copper, Outer::Stone, true, PICK),
    (
        "break-hard-ore",
        Mineral::Ironstone,
        Outer::Stone,
        true,
        PICK,
    ),
    ("break-crystal", Mineral::Quartz, Outer::Crystal, true, PICK),
    (
        "break-cave-node",
        Mineral::Copper,
        Outer::Stone,
        true,
        Stroke { node: true, ..PICK },
    ),
    (
        "break-block",
        Mineral::Basalt,
        Outer::Stone,
        true,
        Stroke {
            dig: DigMode::Block,
            ..PICK
        },
    ),
    (
        "break-level",
        Mineral::Basalt,
        Outer::Stone,
        true,
        Stroke {
            dig: DigMode::Level,
            ..PICK
        },
    ),
    ("hands-dig", Mineral::Basalt, Outer::Soil, false, HANDS),
    ("hands-break", Mineral::Basalt, Outer::Soil, true, HANDS),
];

/// Every event that is one strike as the game sends it: its name, its recipe, its matter and its
/// level. A refused dig on the base, a cave or a fill clanks on stone; a tool too soft clanks on the
/// stone of the rock, here a crystal.
const PLAIN: [(&str, Kind, Matter, f32); 3] = [
    ("refused", Kind::Clank, Matter::Stone, 0.71),
    ("too-soft", Kind::Clank, Matter::Crystal, 0.63),
    ("pickup", Kind::Pickup, Matter::Stone, 0.45),
];

/// Returns every event of mining: its name and the strikes it plays at once.
fn events() -> Vec<(&'static str, Vec<Strike>)> {
    let blows = BLOWS.iter().map(|(name, mineral, outer, broke, stroke)| {
        let blow = Hewn {
            at: Vec3::ZERO,
            mineral: *mineral,
            outer: *outer,
            broke: *broke,
        };
        (
            *name,
            hew(&blow, stroke).into_iter().flatten().collect::<Vec<_>>(),
        )
    });
    let plain = PLAIN
        .iter()
        .map(|(name, kind, matter, level)| (*name, vec![Strike::of(*kind, *matter, *level)]));
    blows.chain(plain).collect()
}

/// Renders take `take` of `strikes` through a mixer where nothing else sounds, every strike pushed
/// at [`LANDS`] with a seed of the take.
fn record(strikes: &[Strike], take: u8) -> Vec<[f32; 2]> {
    let quiet = AudioScene {
        altitude_fade: 0.0,
        ..AudioScene::default()
    };
    let (mut mixer, shared) = mixer(&quiet);
    let lands = frames(LANDS);
    let mut out = Vec::with_capacity(frames(SECONDS));
    for i in 0..frames(SECONDS) {
        for (k, strike) in strikes.iter().enumerate().filter(|_| i == lands) {
            let seed = (157 * u32::from(take) + 31 * k as u32) as u8 | 1;
            let seeded = Strike { seed, ..*strike };
            assert!(shared.push(AudioCue::Strike(seeded), &Spot::FLAT));
        }
        out.push(mixer.frame());
    }
    out
}

/// Returns the peak of `sound` after checking it: under full scale, heard, and with its last tenth
/// far quieter than its peak, so it has died away.
fn check(name: &str, sound: &[[f32; 2]]) -> f32 {
    let peak_of = |part: &[[f32; 2]]| part.iter().flatten().fold(0.0_f32, |p, x| p.max(x.abs()));
    let peak = peak_of(sound);
    let tail = peak_of(&sound[sound.len() * 9 / 10..]);
    assert!(peak <= CEILING && peak > 0.005, "{name}: peak {peak}");
    assert!(
        tail < 0.1 * peak,
        "{name}: tail {tail} against a peak of {peak}"
    );
    peak
}

/// Renders three takes of every event of mining into the folder `SHIP_AUDIO_DIR` names, as
/// `mining-<event>-<n>.wav`, and does nothing without it. Every take stays within full scale, is
/// heard and dies away.
#[test]
fn mining_takes_render() {
    let Some(dir) = std::env::var_os("SHIP_AUDIO_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    for (name, strikes) in events() {
        for take in 1..=TAKES {
            let sound = record(&strikes, take);
            let peak = check(name, &sound);
            let path = Path::new(&dir).join(format!("mining-{name}-{take}.wav"));
            write(&path, &sound).expect("the file can be written");
            println!("{}: peak {peak:.3}", path.display());
        }
    }
}
