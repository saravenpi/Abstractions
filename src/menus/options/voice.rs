//! The voice rows of the audio tab: the volume of the other players, the open microphone, and the
//! microphone, chosen among those the system offers when the settings open.

use bevy::prelude::*;

use super::field::{Field, bump_tenths, step};
use super::format::on_off;
use super::names::ELLIPSIS;
use crate::menus::Menu;
use crate::settings::{Audio, Settings};
use crate::ui::theme;
use crate::ui::units::fixed;

/// The microphones the system offers, by name, read each time the settings open.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct Microphones(pub Vec<String>);

/// Returns the microphone `dir` places from `current` among the one the system picks, written
/// empty, then `mics`, going round at the ends. A name no longer offered counts as the first.
pub fn next_mic(current: &str, mics: &[String], dir: i32) -> String {
    let named = mics.iter().map(String::as_str);
    let choices: Vec<&str> = std::iter::once("").chain(named).collect();
    let at = choices.iter().position(|mic| *mic == current).unwrap_or(0) as i32;
    let count = choices.len() as i32;
    choices[(at + dir).rem_euclid(count) as usize].to_string()
}

/// Steps a setting by `dir`: the voice rows here, the microphone through `mics`, every other row
/// as [`step`] does.
pub fn adjust(settings: &mut Settings, field: Field, dir: i32, mics: &[String]) {
    let audio = &mut settings.audio;
    match field {
        Field::VoiceVolume => audio.voice = bump_tenths(audio.voice, dir, 0.0, 1.0),
        Field::OpenMic => audio.open_mic = !audio.open_mic,
        Field::Microphone => audio.microphone = next_mic(&audio.microphone, mics, dir),
        _ => step(settings, field, dir),
    }
}

/// Returns `text` cut to `max` characters, the last one an ellipsis when it was longer.
fn cut(text: &str, max: usize) -> String {
    match text.chars().count() > max {
        true => text.chars().take(max - 1).chain([ELLIPSIS]).collect(),
        false => text.to_string(),
    }
}

/// Formats a voice setting, or nothing for another field.
pub fn display(audio: &Audio, field: Field) -> Option<String> {
    match field {
        Field::VoiceVolume => Some(fixed(audio.voice, 1)),
        Field::OpenMic => Some(on_off(audio.open_mic)),
        Field::Microphone if audio.microphone.is_empty() => Some("System".to_string()),
        Field::Microphone => Some(cut(&audio.microphone, theme::VALUE_CHARS)),
        _ => None,
    }
}

/// Reads the microphones the system offers. Tests read none: they must not touch a device.
fn list(mut mics: ResMut<Microphones>) {
    if !cfg!(test) {
        mics.0 = crate::audio::microphones();
    }
}

/// Registers the list of microphones, read as the settings open.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Microphones>()
        .add_systems(OnEnter(Menu::Settings), list);
}
