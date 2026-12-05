//! Computer tests: every row of the first block of a card, what decides whether to go there,
//! stays on one row of the detail panel of the map with the longest words it can say. A row
//! that does not fit sends its value to a second line, which breaks the block.

use super::detail::Row;
use super::feel::{gravity_feel, heat, lift, tail};
use super::giant::NO_GROUND;
use super::odds::{likely, lives, percent};
use super::stones::{LABEL, VALUE_CHARS};
use super::tests_fit::planets;
use super::words::temperature;
use crate::life::Rung;
use crate::map::screen::measure::{FACT_GAP, INNER};
use crate::map::screen::sheet::UNKNOWN;
use crate::ui::units::{gravity_si, pressure_bar};
use crate::ui::{Role, theme};
use crate::universe::{STANDARD_GRAVITY, Universe};

/// Returns the width in pixels of a measure written on one row as the panel lays it out: its
/// icon, its label, the least gap, its value and, when it has some, its words in small text.
fn across(label: &str, value: &str, note: &str) -> f32 {
    let wide = |words: &str, role: Role| words.chars().count() as f32 * role.glyph();
    let named = theme::ICON + theme::ICON_GAP + wide(label, Role::Body);
    let noted = [0.0, theme::ICON_GAP + wide(note, Role::Small)][usize::from(!note.is_empty())];
    named + FACT_GAP + wide(value, Role::Body) + noted
}

/// Fails when the measure does not stay on one row of the panel.
fn fits(label: &str, value: &str, note: &str) {
    let wide = across(label, value, note);
    assert!(wide <= INNER, "{label} {value} {note}: {wide} of {INNER}");
}

/// The pull, the air and the temperature stay on one row from the weakest to far past what a
/// planet has, with each word that can follow them.
#[test]
fn the_pull_the_air_and_the_heat_stay_on_one_row() {
    for pull in [0.1, 2.9, 7.8, 12.2, 19.6, 99.9, 250.0] {
        let feel = tail(gravity_feel(pull / STANDARD_GRAVITY));
        fits("Gravity", &gravity_si(pull), &feel);
        fits("Gravity", &gravity_si(pull), NO_GROUND);
    }
    for air in [0.0, 0.004, 0.49, 1.33, 92.0, 250.0, 99_900.0] {
        fits("Air", &pressure_bar(air), &tail(lift(air)));
        fits("Deck air", &pressure_bar(air), "");
    }
    for kelvin in [3.0, 150.0, 260.0, 290.0, 350.0, 2000.0, 9999.0] {
        fits("Temperature", &temperature(kelvin), heat(kelvin));
    }
}

/// The line on life stays on one row for every rung and every chance, and so do the longest
/// value of the stones and a value that is not known under the longest label.
#[test]
fn life_the_stones_and_the_unknown_stay_on_one_row() {
    let low = [None, Some(Rung::Mats), Some(Rung::Soft)];
    let high = [Some(Rung::Shelled), Some(Rung::Skeletal), Some(Rung::Old)];
    for rung in low.into_iter().chain(high) {
        let state = ["Barren", "Alive"][usize::from(rung.is_some())];
        fits("Life", lives(rung), state);
    }
    for chance in [0.0, 0.04, 0.2, 0.5, 0.99, 1.0] {
        fits("Life", &percent(chance), likely(chance));
    }
    fits(LABEL, &"x".repeat(VALUE_CHARS), "");
    fits("Temperature", UNKNOWN, "");
}

/// On the card of every class of planet, of a gas giant, of a moon and of a planet not
/// charted, every row above the first heading stays on one row.
#[test]
fn the_first_block_of_every_card_stays_on_one_row() {
    let universe = Universe::new(7);
    for shown in planets(&universe) {
        let block = |row: &&Row| !matches!(row, Row::Heading(..));
        for row in shown.rows.iter().take_while(block) {
            if let Row::Stat {
                label, value, note, ..
            } = row
            {
                fits(label, value, note);
            }
        }
    }
}
