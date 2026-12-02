//! Tests of the rules around the stack: the setting that filters toasts by weight, the sound of
//! each weight, which entry is heard, and reduce motion.

use super::stack::Stack;
use super::time::slide;
use super::{cue, passes};
use crate::audio::{AudioCue, ChirpKind};
use crate::settings::{Settings, Toasts};
use crate::ui::{Icon, Toast, Weight, motion};

/// Every weight, from the lightest.
const WEIGHTS: [Weight; 4] = [Weight::Note, Weight::Good, Weight::Warn, Weight::Great];

/// Returns an ordinary toast that says `title`.
fn note(title: &str) -> Toast {
    Toast::note(Icon::Pack, title)
}

/// All lets every weight through, important only warnings and rare things, off nothing; a new
/// settings file and one of an older version show them all.
#[test]
fn the_setting_filters_by_weight() {
    assert!(
        WEIGHTS
            .into_iter()
            .all(|weight| passes(Toasts::All, weight))
    );
    assert!(
        !WEIGHTS
            .into_iter()
            .any(|weight| passes(Toasts::Off, weight))
    );
    let important = WEIGHTS.map(|weight| passes(Toasts::Important, weight));
    assert_eq!(important, [false, false, true, true]);
    assert_eq!(Settings::default().gameplay.toasts, Toasts::All);
    let old: Settings = toml::from_str("[gameplay]\nblood = false\n").unwrap();
    assert_eq!(old.gameplay.toasts, Toasts::All);
    for step in Toasts::ALL {
        let mut settings = Settings::default();
        settings.gameplay.toasts = step;
        let text = toml::to_string(&settings).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.gameplay.toasts, step, "{text}");
    }
    assert_eq!(Toasts::All.moved(-1), Toasts::All);
    assert_eq!(Toasts::All.moved(1), Toasts::Important);
    assert_eq!(Toasts::Off.moved(1), Toasts::Off);
}

/// An ordinary toast is silent, and a rare one has a sound no other weight has.
#[test]
fn a_rare_toast_has_its_own_sound() {
    assert_eq!(cue(Weight::Note), None);
    let great = cue(Weight::Great);
    assert_eq!(great, Some(AudioCue::Chirp(ChirpKind::Delight)));
    assert!(
        [Weight::Good, Weight::Warn]
            .map(cue)
            .iter()
            .all(|other| other.is_some() && *other != great)
    );
}

/// The heaviest toast that enters in a frame is the one heard, and a frame where none enters is
/// silent.
#[test]
fn the_heaviest_entry_is_heard() {
    let mut stack = Stack::default();
    stack.push(note("a").weighing(Weight::Good));
    stack.push(note("b").weighing(Weight::Great));
    stack.push(note("c").weighing(Weight::Warn));
    assert_eq!(stack.tick(0.0, true), Some(Weight::Great));
    assert_eq!(stack.tick(0.1, true), None);
}

/// A toast slides in from the edge and rests on its place; with reduce motion it never moves.
#[test]
fn reduce_motion_takes_the_slide_away() {
    assert_eq!(slide(0.0, false), motion::TOAST_SLIDE);
    assert_eq!(slide(motion::TOAST_IN, false), 0.0);
    assert_eq!(slide(10.0, false), 0.0);
    let half = slide(motion::TOAST_IN * 0.5, false);
    assert!(half > 0.0 && half < motion::TOAST_SLIDE);
    assert_eq!(slide(0.0, true), 0.0);
    assert_eq!(slide(motion::TOAST_IN * 0.5, true), 0.0);
}
