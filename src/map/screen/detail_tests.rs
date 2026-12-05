//! Width tests of the detail panel: every label and every value of every card fits one line
//! of the panel in body text, every heading fits, and what Go says fits three lines. They
//! replace the width tests of the old side panel, which held 40 characters of small text.

use crate::computer::tests_fit::{far, planets};
use crate::computer::{Block, Keys, RouteStatus, Row, hud_line};
use crate::map::screen::keys::ACTS;
use crate::map::screen::measure::DETAIL;
use crate::map::screen::offers::Act;
use crate::map::screen::sheet::UNKNOWN;
use crate::ui::{Role, theme};
use crate::universe::Universe;

/// Width in pixels the panel leaves for its rows, inside its padding.
const INNER: f32 = DETAIL - 2.0 * theme::S4;

/// Returns the width in pixels of `words` written in `role`.
fn wide(words: &str, role: Role) -> f32 {
    words.chars().count() as f32 * role.glyph()
}

/// Returns true when `row` fits the panel: the label of a measure after its icon and its
/// value each on one line of body text, and a heading in its spaced capitals. A sentence
/// wraps, so it always fits.
fn fits(row: &Row) -> bool {
    match row {
        Row::Heading(_, name) => {
            let spaced = name.chars().count() as f32 * theme::CAPS_SPACING;
            wide(name, Role::Small) + spaced <= INNER
        }
        Row::Stat { label, value, .. } => {
            let named = theme::ICON + theme::ICON_GAP + wide(label, Role::Body);
            named <= INNER && wide(value, Role::Body) <= INNER
        }
        Row::Note(_) | Row::Meaning(_) => true,
    }
}

/// Every row of the card of every class of planet, of a gas giant with the most moons and
/// wide rings, of a moon, of a planet not charted, of a star and of a galaxy fits the panel,
/// and so does a value that is not known.
#[test]
fn every_row_fits_the_panel() {
    let universe = Universe::new(7);
    assert!(wide(UNKNOWN, Role::Body) <= INNER);
    for shown in planets(&universe).into_iter().chain(far(&universe)) {
        let wide = shown.rows.iter().find(|row| !fits(row));
        assert!(wide.is_none(), "{wide:?}");
    }
}

/// Every sentence Go can say fits three lines of small text under the buttons, with a name
/// of 28 letters and the longest key names.
#[test]
fn what_go_says_fits_three_lines() {
    let keys = Keys {
        rise: "Space".to_string(),
        go: "Num Enter".to_string(),
    };
    let star = Block::Inside {
        star: true,
        lock: 50,
        tenths: 30,
    };
    let route = [
        RouteStatus::Blocked(Block::OnFoot),
        RouteStatus::Blocked(Block::Landed),
        RouteStatus::Blocked(star),
        RouteStatus::Climbing,
        RouteStatus::Dropping,
        RouteStatus::Aligning(50),
        RouteStatus::Spooling,
        RouteStatus::InWarp,
        RouteStatus::Arrived,
    ];
    for status in route {
        let words = hud_line(&"x".repeat(28), status, &keys);
        assert!(wide(&words, Role::Small) <= 3.0 * INNER, "{words}");
    }
}

/// Every action of the panel has a key to show on its button: the Go key of the settings, or
/// a key of its own.
#[test]
fn every_action_has_a_key() {
    let acts = [
        Act::Open,
        Act::Go,
        Act::Home,
        Act::Pin,
        Act::Rename,
        Act::Remove,
        Act::Back,
    ];
    for act in acts {
        let own = ACTS.iter().any(|(_, other)| *other == act);
        assert!(own || act == Act::Go, "{act:?}");
    }
}
