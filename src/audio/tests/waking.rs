//! The loading cover: the sounds of the world hold silent under it and come up as it lifts,
//! while the interface plays from the start.

use super::rig::rms;
use super::{frames, mixer};
use crate::audio::cue::AudioCue;
use crate::audio::scene::AudioScene;
use crate::audio::shared::Param;
use crate::audio::spatial::Spot;
use crate::settings::Audio as Volumes;

/// Returns a windy, rainy day.
fn storm() -> AudioScene {
    AudioScene {
        wind: 1.0,
        rain: 1.0,
        ..AudioScene::default()
    }
}

/// Returns the volumes of these tests: the music off, so that only the world sounds.
fn quiet() -> Volumes {
    Volumes {
        music: 0.0,
        ..Volumes::default()
    }
}

/// Returns the root mean square of the left channel over the last two of three seconds of the
/// storm with the sounds of the world at level `waking`, as the feed sets it.
fn heard(waking: f32) -> f64 {
    let (mut mixer, shared) = mixer(&storm());
    shared.publish(&storm(), &quiet());
    shared.set(Param::World, waking);
    let sound: Vec<f32> = (0..frames(3.0)).map(|_| mixer.frame()[0]).collect();
    rms(&sound[frames(1.0)..])
}

/// Under the cover the world is silent, halfway up it sounds softer than once the cover is gone.
#[test]
fn the_world_comes_up_as_the_cover_lifts() {
    let (covered, halfway, full) = (heard(0.0), heard(0.5), heard(1.0));
    assert!(
        covered < 1.0e-6,
        "the world sounds under the cover: {covered}"
    );
    assert!(
        halfway > 0.3 * full && halfway < 0.7 * full,
        "{halfway} {full}"
    );
}

/// Under the cover the interface still sounds.
#[test]
fn the_interface_sounds_under_the_cover() {
    let (mut mixer, shared) = mixer(&storm());
    shared.publish(&storm(), &quiet());
    shared.set(Param::World, 0.0);
    shared.push(AudioCue::UiConfirm, &Spot::FLAT);
    let sound: Vec<f32> = (0..frames(0.5)).map(|_| mixer.frame()[0]).collect();
    assert!(rms(&sound) > 1.0e-4, "the interface fell silent");
}
