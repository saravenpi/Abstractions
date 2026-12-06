//! Tests that the label column of every stat row holds its longest label, so no meter starts
//! inside a label: the rows of the robot figure in the plain column, the rows of the item details,
//! those of a tool included, in the wide one. `UiScale` scales the text and the columns alike, so
//! a label that fits at the 720 pixel reference fits at every interface size.

use super::grid_detail::BAR_LABEL;
use super::sheet::{Sheet, gauges};
use super::tests_fit::wide;
use super::view::DETAIL_LEAST;
use crate::craft::build::Intent;
use crate::ui::{Role, STAT_LABEL, STAT_METER, theme};

/// The labels of the rows of the robot figure.
const FIGURE: [&str; 4] = ["Health", "Shield", "Armour", "Slots"];

/// The labels of the rows of the item details: a stone, a firearm and an armour piece.
const DETAILS: [&str; 9] = [
    "Hardness",
    "Toughness",
    "Strength",
    "Stiffness",
    "Velocity",
    "Damage",
    "Reload",
    "Defense",
    "Shield",
];

/// Returns true when `label` in small text is no wider than a label column `column` pixels wide.
fn fits(label: &str, column: f32) -> bool {
    wide(label.chars().count(), Role::Small.size()) <= column
}

/// The figure fits the plain column; the details fit the wide one, every tool gauge included.
/// "Toughness" is why the details need it: in the plain column its meter starts inside the word.
#[test]
fn every_stat_label_fits_its_column() {
    let sheet = Sheet {
        mass: 1.0,
        reach: 1.0,
        speed: 1.0,
        depth: 1.0,
        life: Some(1.0),
    };
    let intents = [Intent::Cut, Intent::Pierce, Intent::Crush, Intent::Throw];
    let tools = intents
        .into_iter()
        .flat_map(|intent| gauges(&sheet, intent));
    for label in FIGURE {
        assert!(fits(label, STAT_LABEL), "{label} in {STAT_LABEL} px");
    }
    for label in DETAILS.into_iter().chain(tools.map(|gauge| gauge.label)) {
        assert!(fits(label, BAR_LABEL), "{label} in {BAR_LABEL} px");
    }
    assert!(!fits("Toughness", STAT_LABEL));
}

/// A bar of the details of an item holds its label, its meter and its value on the narrowest
/// detail panel.
#[test]
fn a_detail_bar_fits_the_narrowest_panel() {
    let row = BAR_LABEL + STAT_METER + 2.0 * theme::S2 + wide(9, Role::Small.size());
    assert!(row <= DETAIL_LEAST - 2.0 * theme::S4);
}
