//! The offline renderer of the calm and the angry voices: a few species each call twice at rest, then
//! threaten, attack, chase and cry in pain, written as one WAV file a species beside the takes of the
//! ship. Every file shares one gain, so a big animal stays louder than a small one.
//!
//! It runs only when `SHIP_AUDIO_DIR` names the folder to write to:
//! `SHIP_AUDIO_DIR=/tmp/voices cargo test --features dev --lib -- audio::tests::render_voices --nocapture`.
//!
//! Each species is built as the game builds it, from its guild, habitat, mass and length, and calls
//! alone from straight ahead with no air and no room between it and the ears.

use std::path::Path;

use super::render::write;
use super::{RATE, frames};
use crate::audio::call::Call;
use crate::audio::cue::AudioCue;
use crate::audio::cues::Pool;
use crate::audio::spatial::Spot;
use crate::life::body::Locomotion;
use crate::life::herd::fixtures::{role, species};
use crate::life::signs::calls::{Cry, voice};
use crate::life::{Activity, Guild, Habitat, Rung, Species};

/// One animal: file name, guild, habitat, kilograms, metres long.
type Beast = (&'static str, Guild, Habitat, f32, f32);

/// The animals, small to big.
const BEASTS: [Beast; 7] = [
    ("31_grazer_5kg", Guild::Grazer, Habitat::Ground, 5.0, 0.5),
    (
        "32_grazer_400kg",
        Guild::Grazer,
        Habitat::Ground,
        400.0,
        2.4,
    ),
    (
        "33_browser_900kg",
        Guild::Browser,
        Habitat::Ground,
        900.0,
        3.2,
    ),
    ("34_flyer_40kg", Guild::Grazer, Habitat::Air, 40.0, 1.6),
    ("35_hunter_60kg", Guild::Hunter, Habitat::Ground, 60.0, 1.4),
    (
        "36_hunter_500kg",
        Guild::Hunter,
        Habitat::Ground,
        500.0,
        2.8,
    ),
    ("37_hunter_3t", Guild::Hunter, Habitat::Ground, 3000.0, 5.5),
];

/// The calls of every animal, in order, and how hard each is pushed: twice at rest, then angry,
/// then hurt.
const TURNS: [(Cry, u8); 6] = [
    (Cry::Contact, 0),
    (Cry::Contact, 0),
    (Cry::Threat, 0),
    (Cry::Attack, 1),
    (Cry::Chase, 0),
    (Cry::Pain, 2),
];

/// Seconds of silence after each call.
const GAP: f32 = 0.6;

/// Most seconds one call may last.
const LONGEST: f32 = 8.0;

/// Peak of the loudest file, against a full scale of 1.
const PEAK: f32 = 0.9;

/// Returns the animal of `beast` as species number `index`.
fn animal(index: u16, &(_, guild, habitat, kg, length): &Beast) -> Species {
    let mut one = species(index, role(guild, habitat, Activity::Day, 2.0), kg);
    one.body.length = length;
    if habitat == Habitat::Air {
        one.body.locomotion = Locomotion::Fly;
    }
    one
}

/// Renders the calls of `one`, each alone in a fresh pool, with a gap after each.
fn record(one: &Species) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for (k, (cry, force)) in TURNS.into_iter().enumerate() {
        let call = Call {
            voice: voice(one, Rung::Skeletal),
            cry,
            one: k as u8,
            mass: one.history.mass,
            force,
        };
        let mut pool = Pool::new(RATE);
        pool.play(AudioCue::Call(call), &Spot::FLAT);
        for _ in 0..frames(LONGEST) {
            if !pool.busy() {
                break;
            }
            out.push(pool.frame());
        }
        out.resize(out.len() + frames(GAP), [0.0; 2]);
    }
    out
}

/// Renders every animal into the folder `SHIP_AUDIO_DIR` names, and does nothing without it. Every
/// take is finite and heard, and all share one gain that brings the loudest to [`PEAK`].
#[test]
fn voice_takes_render() {
    let Some(dir) = std::env::var_os("SHIP_AUDIO_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    let takes: Vec<(&str, Vec<[f32; 2]>)> = (0_u16..)
        .zip(&BEASTS)
        .map(|(i, beast)| (beast.0, record(&animal(40 + i, beast))))
        .collect();
    let samples = || takes.iter().flat_map(|(_, sound)| sound.iter().flatten());
    let peak = samples().fold(0.0_f32, |p, x| p.max(x.abs()));
    assert!(
        peak > 1e-3 && samples().all(|x| x.is_finite()),
        "peak {peak}"
    );
    let gain = PEAK / peak;
    for (name, sound) in &takes {
        let scaled: Vec<[f32; 2]> = sound.iter().map(|[l, r]| [l * gain, r * gain]).collect();
        let path = Path::new(&dir).join(format!("{name}.wav"));
        write(&path, &scaled).expect("the file can be written");
        println!("{}", path.display());
    }
}
