//! What the chest screen adds for the hold of a ship: its title, the row of its mounts under the
//! cargo, and the line that says what the ship carries and what power and heat it has to spare.

use abstractions_net::chest::{PlaceableKind, PlacedProp};
use bevy::prelude::*;

use super::hold;
use super::ui::ChestHolder;
use crate::craft::ui::chest_page::heading;
use crate::ui::units::{mass, plain};
use crate::ui::{Role, column, text, theme};

/// Marks the line under the mounts that says the budgets of the ship.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Budgets;

/// Returns true when `prop` is the hold of a ship.
pub(super) fn is_hold(prop: Option<&PlacedProp>) -> bool {
    prop.is_some_and(|prop| prop.kind == PlaceableKind::Hold)
}

/// Returns the title of the screen and of the grid of `prop`.
pub(super) fn title(prop: Option<&PlacedProp>) -> &'static str {
    match is_hold(prop) {
        true => "Hold",
        false => "Chest",
    }
}

/// Returns the part under the cargo of a hold: the heading of the mounts, their row of cells and
/// the line of the budgets. A chest has the part, never shown.
pub(super) fn mounts(shown: bool) -> impl Bundle {
    let node = Node {
        display: [Display::None, Display::Flex][usize::from(shown)],
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    let line = (Budgets, text("", Role::Small, theme::TEXT_2));
    (
        node,
        children![
            heading("Mounts", ()),
            (ChestHolder::Mounts, column(auto(), theme::S2)),
            line
        ],
    )
}

/// Returns the tooltip of slot `idx` whose item is `named`: for a mount slot of a hold, the name
/// and the kind of the mount first, and "empty" when nothing is fitted.
pub(super) fn slot_tip(idx: usize, named: Option<String>) -> String {
    match hold::point_of(idx) {
        Some(point) => format!(
            "{}, {}: {}",
            point.name,
            point.mount.name(),
            named.as_deref().unwrap_or("empty")
        ),
        None => named.unwrap_or_default(),
    }
}

/// Returns `watts` as a power: "400 W" or "25.5 kW".
fn power(watts: f32) -> String {
    match watts.abs() {
        w if w < 999.5 => format!("{} W", plain(f64::from(w))),
        w => format!("{} kW", plain(f64::from(w) / 1e3)),
    }
}

/// Returns what `left` watts of a budget mean: to spare, or short.
fn spare(left: f32) -> String {
    match left < 0.0 {
        true => format!("{} short", power(left)),
        false => format!("{} to spare", power(left)),
    }
}

/// Returns the line of the budgets of the ship whose hold is `prop`: the mass aboard, then the
/// power and the heat its radiators can still take, at full use of every fitting.
pub(super) fn budget_words(prop: &PlacedProp) -> String {
    let budget = hold::budget(prop);
    format!(
        "{} aboard. Power: {}. Heat: {}.",
        mass(f64::from(hold::mass(prop))),
        spare(budget.power_left()),
        spare(budget.heat_left()),
    )
}

/// Writes the budgets of the open hold `prop` into the line under its mounts.
pub(super) fn write_budgets(
    prop: Option<&PlacedProp>,
    lines: &mut Query<&mut Text, (With<Budgets>, Without<super::ui::Stored>)>,
) {
    let words = prop
        .filter(|prop| is_hold(Some(prop)))
        .map(budget_words)
        .unwrap_or_default();
    for mut line in lines.iter_mut() {
        if line.0 != words {
            line.0.clone_from(&words);
        }
    }
}
