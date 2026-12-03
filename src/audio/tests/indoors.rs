//! The habitat in the whole mix: walking into it out of a storm turns the storm down with no click,
//! the open door lets some of it back in, and walking out brings it all back. With `SHIP_AUDIO_DIR`
//! set the walk is written as `indoors_walk.wav`, to listen to:
//! `SHIP_AUDIO_DIR=/tmp/ship-audio cargo test --features dev --lib -- audio::tests::indoors --nocapture`.

use std::path::Path;
use std::sync::Arc;

use super::render::write;
use super::{CLICK, RATE, Stats, frames, planet};
use crate::audio::mix::Mixer;
use crate::audio::scene::AudioScene;
use crate::audio::shared::Shared;
use crate::settings::Audio as Volumes;

/// Seconds of each leg of the walk.
const LEG: f32 = 3.0;

/// Returns a storm on a planet, heard from `indoors` with the door letting `leak` in.
fn storm(indoors: f32, leak: f32) -> AudioScene {
    AudioScene {
        wind: 0.8,
        rain: 1.0,
        indoors,
        leak,
        ..planet(3)
    }
}

/// Walks out of the storm into the habitat, opens the door, and walks back out, with the music
/// muted; returns every frame and the stats of the last two seconds of each leg.
fn walk() -> (Vec<[f32; 2]>, Vec<Stats>) {
    let shared = Arc::new(Shared::default());
    let volumes = Volumes {
        music: 0.0,
        ..Volumes::default()
    };
    let mut mixer = Mixer::new(RATE, shared.clone());
    let (mut sound, mut legs) = (Vec::new(), Vec::new());
    for scene in [
        storm(0.0, 0.0),
        storm(1.0, 0.0),
        storm(1.0, 0.7),
        storm(0.0, 0.0),
    ] {
        shared.publish(&scene, &volumes);
        let start = sound.len();
        sound.extend((0..frames(LEG)).map(|_| mixer.frame()));
        let settled = &sound[start + frames(1.0)..];
        legs.push(
            settled
                .iter()
                .fold(Stats::default(), |stats, frame| stats.add(*frame)),
        );
    }
    (sound, legs)
}

/// Indoors with the door shut the storm is at least 6 dB down, with the door open it is between
/// that and the open air, and back outside it is as loud as it was; no step of the walk is larger
/// than a click or than the steps the storm makes on its own.
#[test]
fn walking_in_muffles_the_storm_without_a_click() {
    let (sound, legs) = walk();
    let jump = sound
        .iter()
        .fold(Stats::default(), |stats, frame| stats.add(*frame))
        .jump;
    let own = CLICK.max(1.5 * legs[0].jump);
    assert!(jump < own, "jump {jump} against {own}");
    let level: Vec<f64> = legs.iter().map(Stats::rms).collect();
    println!(
        "out {:.4} shut {:.4} door {:.4} out {:.4}",
        level[0], level[1], level[2], level[3]
    );
    assert!(level[1] < 0.5 * level[0], "{level:?}");
    assert!(level[2] > level[1] && level[2] < level[0], "{level:?}");
    assert!((level[3] / level[0] - 1.0).abs() < 0.2, "{level:?}");
    let Some(dir) = std::env::var_os("SHIP_AUDIO_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    write(&Path::new(&dir).join("indoors_walk.wav"), &sound).expect("the file can be written");
}
