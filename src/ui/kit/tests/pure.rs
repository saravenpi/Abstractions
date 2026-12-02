//! Tests of what the kit computes without an app: the marks a skin picks, the colours of a
//! badge, the steps of a stepper and of a slider, and what a field prints.

use bevy::prelude::*;

use crate::ui::kit::toggle::switch_look;
use crate::ui::{
    BadgeTone, Skin, Slider, Stepper, TextField, Tone, edit_text, sweep_offset, theme,
};

/// One skin is the primary action, the glass and the danger pills rest on a fill, and the
/// clear pill dims its label. No skin has a hue: a destructive action is told by its words.
#[test]
fn a_skin_picks_its_marks() {
    let skins = [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger];
    let primary: Vec<bool> = skins.iter().map(|skin| skin.primary()).collect();
    assert_eq!(primary, [true, false, false, false]);
    let rests: Vec<bool> = skins.iter().map(|skin| skin.rests_on_glass()).collect();
    assert_eq!(rests, [false, true, false, true]);
    assert_eq!(Skin::Primary.tone(), Tone::Accent);
    assert_eq!(Skin::Ghost.tone(), Tone::Muted);
    assert_eq!(Skin::Danger.tone(), Tone::Danger);
    assert_eq!(Skin::default(), Skin::Glass);
}

/// A badge is white with ink text when it is the one that matters, and a warning or a danger
/// badge keeps the fill of a plain one and differs by its text.
#[test]
fn a_badge_picks_its_colours() {
    assert_eq!(BadgeTone::Accent.colours(), (theme::PRIMARY, theme::INK));
    assert_eq!(BadgeTone::Neutral.colours().1, theme::TEXT);
    assert_eq!(BadgeTone::Warn.colours().1, theme::WARN);
    assert_eq!(BadgeTone::Danger.colours().1, theme::DANGER);
    assert_eq!(BadgeTone::Warn.colours().0, BadgeTone::Neutral.colours().0);
}

/// A stepper stops at both ends when stepped, wraps when activated, and prints its number with
/// its unit or the name of its step.
#[test]
fn a_stepper_steps_and_prints() {
    let mut plain = Stepper::range(9, 0, 10).by(2, " px");
    assert_eq!(plain.shown(), "9 px");
    assert_eq!(plain.moved(1), 10);
    assert_eq!(plain.moved(-1), 7);
    plain.value = 10;
    assert_eq!(plain.moved(1), 10);
    assert_eq!(plain.next(), 0);
    let named = Stepper::named(1, &["Low", "Medium", "High"]);
    assert_eq!(named.shown(), "Medium");
    assert_eq!((named.min, named.max), (0, 2));
    assert_eq!(named.moved(5), 2);
    assert_eq!(Stepper::range(40, 0, 10).value, 10);
}

/// A slider moves by whole steps, stops at both ends, follows the pointer along its track and
/// prints a whole percentage.
#[test]
fn a_slider_steps_and_follows_the_pointer() {
    let slider = Slider::at(0.5);
    assert!((slider.moved(1) - 0.6).abs() < 1e-5);
    assert!((slider.moved(-1) - 0.4).abs() < 1e-5);
    assert_eq!(Slider::at(1.0).moved(1), 1.0);
    assert_eq!(Slider::at(0.0).moved(-1), 0.0);
    assert_eq!(slider.pointed(-0.5), 0.0);
    assert_eq!(slider.pointed(0.9), 1.0);
    assert!((slider.pointed(-0.21) - 0.3).abs() < 1e-5);
    assert_eq!(slider.shown(), "50%");
    assert_eq!(Slider::at(7.0).value, 1.0);
}

/// A field prints its hint dimmed while empty and idle, its value with a caret while it has the
/// focus, and stars for a secret. Typing stops at its cap, and Backspace removes one character.
#[test]
fn a_field_prints_and_edits() {
    let empty = TextField::new("World name", 4);
    assert_eq!(empty.shown(false), ("World name".to_string(), true));
    assert_eq!(empty.shown(true), ("_".to_string(), false));
    let held = empty.clone().holding("Mira");
    assert_eq!(held.shown(false), ("Mira".to_string(), false));
    assert_eq!(held.shown(true), ("Mira_".to_string(), false));
    assert_eq!(held.hidden().shown(true).0, "****_");
    let mut value = String::from("Mi");
    edit_text(&mut value, false, "ra\nxyz", 4);
    assert_eq!(value, "Mira");
    edit_text(&mut value, true, "", 4);
    assert_eq!(value, "Mir");
}

/// A switch is white with its knob at the right when on, faint with its knob at the left when
/// off, and the sweep of a busy bar stays on its track.
#[test]
fn switches_and_sweeps_hold() {
    assert_eq!(switch_look(true).0, theme::ACCENT);
    assert_eq!(switch_look(true).1, theme::INK);
    assert_eq!(switch_look(true).2, JustifyContent::FlexEnd);
    assert_eq!(switch_look(false).0, theme::HAIRLINE);
    assert_eq!(switch_look(false).2, JustifyContent::FlexStart);
    assert!(
        sweep_offset(0.0).abs() < 1e-4,
        "the sweep starts at the left end"
    );
    for tenth in 0..100 {
        let left = sweep_offset(tenth as f32 * 0.1);
        assert!((0.0..=75.0).contains(&left), "{left}");
    }
}
