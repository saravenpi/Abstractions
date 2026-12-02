//! Tests of the look of buttons: one fill for each state, each stronger than the last, the
//! primary action in white with ink texts, and pill-shaped buttons from the builders.

use super::*;
use crate::ui::{Icon, action, item, link, step_button};

/// Returns the face of a plain button in `look`, chosen or not.
fn plain(look: Look, selected: bool) -> Face {
    Face {
        look,
        selected,
        ..default()
    }
}

/// A marker is invisible at rest and shows in white on the current row.
#[test]
fn marker_shows_only_when_active() {
    assert_eq!(tone_color(Tone::Marker, Look::Rest), Color::NONE);
    assert_eq!(tone_color(Tone::Marker, Look::Active), theme::ACCENT);
    assert_eq!(tone_color(Tone::Muted, Look::Active), theme::TEXT);
}

/// A resting row has no fill, a selected row keeps the selection tint whatever happens to it
/// and brightens its dimmed texts, and a row held down takes the pressed tint.
#[test]
fn the_chosen_row_is_tinted() {
    assert_eq!(surface(plain(Look::Rest, false)), Color::NONE);
    assert_eq!(surface(plain(Look::Rest, true)), theme::SELECT);
    assert_eq!(surface(plain(Look::Active, true)), theme::SELECT);
    assert_eq!(surface(plain(Look::Pressed, false)), theme::PRESSED);
    assert_eq!(shade(Tone::Muted, Look::Rest, false), theme::TEXT_2);
    assert_eq!(shade(Tone::Muted, Look::Rest, true), theme::TEXT);
    assert_eq!(shade(Tone::Danger, Look::Rest, false), theme::TEXT);
    assert_eq!(shade(Tone::Plain, Look::Pressed, true), theme::TEXT);
}

/// Hover, focus and selection are three fills, told apart without a hue: the pointer gives the
/// weakest, the keyboard focus a stronger one, the selection a stronger one still.
#[test]
fn hover_focus_and_selection_differ_by_weight() {
    let hovered = surface(plain(Look::Active, false));
    let focused = surface(Face {
        focused: true,
        ..plain(Look::Active, false)
    });
    let chosen = surface(plain(Look::Rest, true));
    assert_eq!(
        (hovered, focused, chosen),
        (theme::HOVER, theme::FOCUS, theme::SELECT)
    );
    assert!(hovered.alpha() < focused.alpha() && focused.alpha() < chosen.alpha());
    assert!(chosen.alpha() >= 2.0 * hovered.alpha());
}

/// A filled control rests on the raised tint and takes the selection tint while it is the
/// current one, so a field in use stands out from the fields around it.
#[test]
fn a_filled_control_rests_on_the_raised_tint() {
    let field = |look| Face {
        look,
        filled: true,
        ..default()
    };
    assert_eq!(surface(field(Look::Rest)), theme::GLASS_RAISED);
    assert_eq!(surface(field(Look::Active)), theme::SELECT);
    assert_eq!(surface(field(Look::Pressed)), theme::PRESSED);
}

/// The primary action is a white fill in every state, at full strength while it is the current
/// one, and every text on it is ink: no white text on white.
#[test]
fn the_primary_action_is_white_with_ink_texts() {
    let primary = |look| Face {
        look,
        primary: true,
        ..default()
    };
    assert_eq!(surface(primary(Look::Rest)), theme::PRIMARY);
    assert_eq!(surface(primary(Look::Active)), theme::ACCENT);
    assert_eq!(surface(primary(Look::Pressed)), theme::PRIMARY);
    for look in [Look::Rest, Look::Active, Look::Pressed] {
        for tone in [Tone::Plain, Tone::Accent, Tone::Danger] {
            assert_eq!(ink(tone, look), theme::INK);
        }
        assert_eq!(ink(Tone::Key, look), theme::INK_2);
        assert_eq!(ink(Tone::Muted, look), theme::INK_2);
    }
    assert_eq!(ink(Tone::Marker, Look::Rest), Color::NONE);
    assert_eq!(ink(Tone::Marker, Look::Active), theme::INK);
}

/// Returns whether the button spawned from `button` is a pill, and its primary mark.
fn built(button: impl Bundle) -> (bool, Option<Primary>) {
    let mut world = World::new();
    let entity = world.spawn(button).id();
    let radius = world.get::<Node>(entity).expect("a node").border_radius;
    let pill = radius == BorderRadius::all(px(theme::RADIUS_PILL));
    (pill, world.get::<Primary>(entity).copied())
}

/// Every button of the kit is a pill, and one built with an accent label is the primary action.
#[test]
fn buttons_are_pills_and_the_accent_label_makes_the_primary() {
    let made = [
        built(action(Icon::Play, "Play", "Enter", Tone::Accent)),
        built(item(Icon::Plus, "Create", Tone::Accent)),
        built(link(0, Icon::Check, "Save", Tone::Accent)),
    ];
    for found in made {
        assert_eq!(found, (true, Some(Primary(true))));
    }
    let plain = [
        built(action(Icon::Back, "Back", "Esc", Tone::Plain)),
        built(item(Icon::Back, "Back", Tone::Muted)),
        built(link(0, Icon::Back, "Back", Tone::Danger)),
    ];
    for found in plain {
        assert_eq!(found, (true, Some(Primary(false))));
    }
    assert!(built(step_button(Icon::ChevronRight)).0);
}
