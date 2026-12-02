//! Tests of what the kit computes without an app: the fills and the text colours of the pills,
//! the steps of a stepper and of a slider, what a field prints, and the radius scale.

use bevy::prelude::*;

use crate::ui::kit::skin::{fill, ink};
use crate::ui::kit::toggle::switch_look;
use crate::ui::style::Look;
use crate::ui::{
    Face, Ink, Radius, Skin, Slider, Stepper, TextField, edit_text, on_scale, round, sweep_offset,
    theme,
};

/// Returns the face of a pill in `look`, not chosen and usable.
fn face(look: Look) -> Face {
    Face { look, ..default() }
}

/// Every pill shows the focus by its fill: the current one differs from the resting one, and
/// the held one from both. No pill needs a ring.
#[test]
fn every_pill_shows_focus_by_its_fill() {
    for skin in [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger] {
        let rest = fill(skin, face(Look::Rest));
        let current = fill(skin, face(Look::Active));
        let held = fill(skin, face(Look::Pressed));
        assert_ne!(rest, current, "{skin:?}");
        assert_ne!(current, held, "{skin:?}");
        assert_ne!(rest, held, "{skin:?}");
    }
    assert_eq!(fill(Skin::Ghost, face(Look::Rest)), Color::NONE);
    assert_eq!(fill(Skin::Primary, face(Look::Active)), theme::ACCENT);
}

/// The filled pill prints dark on its fill, the danger pill in the danger colour, and a
/// disabled pill of any kind is glass with disabled text. A chosen pill looks held.
#[test]
fn a_pill_colours_its_text_with_its_fill() {
    let rest = face(Look::Rest);
    assert_eq!(ink(Skin::Primary, rest, Ink::Label), theme::INK);
    assert_eq!(ink(Skin::Primary, rest, Ink::Key), theme::INK);
    assert_eq!(ink(Skin::Danger, rest, Ink::Label), theme::DANGER);
    assert_eq!(ink(Skin::Glass, rest, Ink::Label), theme::TEXT);
    assert_eq!(ink(Skin::Glass, rest, Ink::Key), theme::TEXT_2);
    assert_eq!(ink(Skin::Ghost, rest, Ink::Label), theme::TEXT_2);
    assert_eq!(
        ink(Skin::Ghost, face(Look::Active), Ink::Label),
        theme::TEXT
    );
    let off = Face {
        disabled: true,
        ..rest
    };
    let chosen = Face {
        chosen: true,
        ..rest
    };
    for skin in [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger] {
        assert_eq!(fill(skin, off), theme::GLASS, "{skin:?}");
        assert_eq!(ink(skin, off, Ink::Label), theme::TEXT_OFF, "{skin:?}");
        assert_eq!(fill(skin, chosen), fill(skin, face(Look::Pressed)));
    }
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

/// A switch is filled with its knob at the right when on, glass with its knob at the left when
/// off; the sweep of a busy bar stays on its track; a corner is square or a radius token.
#[test]
fn switches_sweeps_and_corners_hold() {
    assert_eq!(switch_look(true).0, theme::ACCENT);
    assert_eq!(switch_look(true).2, JustifyContent::FlexEnd);
    assert_eq!(switch_look(false).0, theme::GLASS_RAISED);
    assert_eq!(switch_look(false).2, JustifyContent::FlexStart);
    for tenth in 0..100 {
        let left = sweep_offset(tenth as f32 * 0.1);
        assert!((0.0..=75.0).contains(&left), "{left}");
    }
    assert!(on_scale(BorderRadius::ZERO));
    assert!(Radius::ALL.into_iter().all(|step| on_scale(round(step))));
    assert_ne!(round(Radius::Small), round(Radius::Medium));
}
