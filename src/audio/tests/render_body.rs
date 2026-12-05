//! The offline renderer of the body of the robot: the hurt sounds of a blow, the pump of a robot
//! near falling, its power going down, and the repair station mending it to whole. Each take
//! plays through the real mixer alone, with no world around it, and is written as a WAV file
//! beside the takes of the ship.
//!
//! It runs only when `SHIP_AUDIO_DIR` names the folder to write to:
//! `SHIP_AUDIO_DIR=/tmp/ship-audio cargo test --features dev --lib -- audio::tests::render_body`.

use std::path::Path;

use super::render::write;
use super::{RATE, frames, mixer};
use crate::audio::cue::AudioCue;
use crate::audio::dsp::limit::CEILING;
use crate::audio::impact::{Kind, Matter, Strike};
use crate::audio::scene::AudioScene;
use crate::audio::spatial::Spot;

/// Frames between two readings of the body, as the game hands them over once a frame.
const TICK: usize = 800;

/// The body at a moment of a take: its health and whether the station mends it.
type Body = fn(f32) -> (f32, bool);

/// One take: its file name, its length in seconds, the body over time, and the blows in it as
/// their second, recipe and level.
type Take = (&'static str, f32, Body, &'static [(f32, Kind, f32)]);

/// Every take of the body.
const TAKES: [Take; 5] = [
    (
        "body-hurt-light",
        3.4,
        |_| (0.9, false),
        &[
            (0.2, Kind::Hurt, 0.45),
            (1.2, Kind::Hurt, 0.7),
            (2.2, Kind::Hurt, 1.0),
        ],
    ),
    (
        "body-hurt-heavy",
        2.6,
        |_| (0.7, false),
        &[(0.2, Kind::Wrecked, 0.7), (1.3, Kind::Wrecked, 1.0)],
    ),
    ("body-low-health", 10.0, |t| (0.24 - 0.022 * t, false), &[]),
    (
        "body-power-down",
        3.5,
        |t| (if t < 0.5 { 0.04 } else { 0.0 }, false),
        &[],
    ),
    (
        "body-repair",
        10.0,
        |t| ((0.3 + 0.1 * t).min(1.0), t < 7.0),
        &[],
    ),
];

/// Renders `take` through a mixer where nothing else sounds, the body read every [`TICK`] frames
/// and each blow pushed at the frame it is due.
fn record(take: &Take) -> Vec<[f32; 2]> {
    let (name, seconds, body, blows) = *take;
    let quiet = AudioScene {
        altitude_fade: 0.0,
        ..AudioScene::default()
    };
    let (mut mixer, shared) = mixer(&quiet);
    let mut due = blows.iter().enumerate().peekable();
    let mut out = Vec::with_capacity(frames(seconds));
    for i in 0..frames(seconds) {
        let t = i as f32 / RATE;
        if i % TICK == 0 {
            let (health, mending) = body(t);
            shared.publish_body(health, mending);
        }
        while let Some((n, (_, kind, level))) = due.next_if(|(_, (at, _, _))| *at <= t) {
            let strike = Strike {
                variant: n as u8,
                ..Strike::of(*kind, Matter::Robot, *level)
            };
            assert!(shared.push(AudioCue::Strike(strike), &Spot::FLAT), "{name}");
        }
        out.push(mixer.frame());
    }
    out
}

/// Renders every take of the body into the folder `SHIP_AUDIO_DIR` names, and does nothing
/// without it. Every take stays within full scale and is heard.
#[test]
fn body_takes_render() {
    let Some(dir) = std::env::var_os("SHIP_AUDIO_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    for take in &TAKES {
        let sound = record(take);
        let peak = sound.iter().flatten().fold(0.0_f32, |p, x| p.max(x.abs()));
        assert!(peak <= CEILING && peak > 0.005, "{}: {peak}", take.0);
        let path = Path::new(&dir).join(format!("{}.wav", take.0));
        write(&path, &sound).expect("the file can be written");
        println!("{}: peak {peak:.3}", path.display());
    }
}
