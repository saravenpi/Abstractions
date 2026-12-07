//! Tests of the voice rows: stepping them, and the microphone chosen among those offered.

use super::field::Field;
use super::rig::display;
use super::voice::{adjust, next_mic};
use crate::settings::Settings;

/// Returns the names of two microphones, one longer than the value column.
fn mics() -> Vec<String> {
    vec!["MacBook Pro Microphone".to_string(), "USB".to_string()]
}

/// The microphone goes round the one the system picks and those offered, and a name no longer
/// offered counts as the system one.
#[test]
fn the_microphone_goes_round_the_offered_ones() {
    let mics = mics();
    assert_eq!(next_mic("", &mics, 1), mics[0]);
    assert_eq!(next_mic(&mics[0], &mics, 1), "USB");
    assert_eq!(next_mic("USB", &mics, 1), "");
    assert_eq!(next_mic("", &mics, -1), "USB");
    assert_eq!(next_mic("Gone", &mics, 1), mics[0]);
    assert_eq!(next_mic("", &[], 1), "");
}

/// The rows step and show their values; a long microphone name is cut with an ellipsis.
#[test]
fn the_voice_rows_step_and_show() {
    let mut settings = Settings::default();
    assert_eq!(display(&settings, Field::Microphone), "System");
    assert_eq!(display(&settings, Field::OpenMic), "Off");
    adjust(&mut settings, Field::OpenMic, 1, &[]);
    assert_eq!(display(&settings, Field::OpenMic), "On");
    adjust(&mut settings, Field::VoiceVolume, -2, &[]);
    assert_eq!(display(&settings, Field::VoiceVolume), "0.8");
    adjust(&mut settings, Field::Microphone, 1, &mics());
    let shown = display(&settings, Field::Microphone);
    assert_eq!(shown.chars().count(), crate::ui::theme::VALUE_CHARS);
    assert!(
        shown.starts_with("MacBook") && shown.ends_with('\u{2026}'),
        "{shown}"
    );
    adjust(&mut settings, Field::Master, -1, &[]);
    assert_eq!(display(&settings, Field::Master), "0.9");
}
