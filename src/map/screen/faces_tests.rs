//! Tests of the rows of the list: a row wears the icon of what it is, the Go icon when the
//! course leads there, and is dimmed while the place was never visited. It replaces the test
//! of the cells of the old result rows; the ship is now told by the word at the right end of
//! its row, not by an icon.

use super::{badge, short};
use crate::computer::{Line, Target};
use crate::ui::{Icon, theme};
use crate::universe::{BodyId, GalaxyId, StarId};

/// Returns a row for `target`, visited or not.
fn line(target: Target, visited: bool) -> Line {
    Line {
        title: "Kolva".to_string(),
        detail: String::new(),
        target,
        distance: 0.0,
        visited,
        at: Default::default(),
    }
}

/// A star, a planet, a moon and a galaxy each wear their own icon. A place never visited is
/// dimmed. The row the course leads to wears the Go icon in full white, visited or not.
#[test]
fn a_row_shows_what_it_is_and_whether_it_was_visited() {
    let planet = BodyId::default();
    let moon = BodyId { moon: 1, ..planet };
    let cases = [
        (
            Target::Star(StarId::default()),
            false,
            Icon::Sun,
            theme::TEXT_2,
        ),
        (Target::Body(planet), true, Icon::Planet, theme::TEXT),
        (Target::Body(moon), true, Icon::Moon, theme::TEXT),
        (
            Target::Galaxy(GalaxyId::default()),
            false,
            Icon::Galaxy,
            theme::TEXT_2,
        ),
    ];
    for (target, visited, icon, color) in cases {
        assert_eq!(badge(&line(target, visited), false), (icon, color));
        assert_eq!(badge(&line(target, visited), true), (Icon::Go, theme::TEXT));
    }
}

/// A moon is listed by its own name under its planet, whose name it drops, even when the
/// planet is tagged as home. A planet and a moon listed without its planet keep their names.
#[test]
fn a_moon_drops_the_name_of_its_planet() {
    let planet = BodyId::default();
    let moon = BodyId { moon: 3, ..planet };
    let named = |target, title: &str| Line {
        title: title.to_string(),
        ..line(target, true)
    };
    let lines = [
        named(Target::Body(planet), "Kolva d (Home)"),
        named(Target::Body(moon), "Kolva d III"),
    ];
    assert_eq!(short(&lines, 0), "Kolva d (Home)");
    assert_eq!(short(&lines, 1), "III");
    assert_eq!(short(&lines[1..], 0), "Kolva d III");
}
