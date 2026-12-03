//! The controls reference: every action on foot and in the ship with its current key. Its lines
//! are laid out as the rows of the other tabs are: the action on the label line, the key at the
//! left of the value zone.

use bevy::prelude::*;

use super::Tab;
use super::field::{Bind, Field};
use super::fixed::{FOOT_KEYS, named};
use super::format::display;
use super::pages::page;
use super::rows::value;
use crate::settings::{KeyLabels, Settings};
use crate::ui::{
    Icon, Role, Tone, cell, entry, icon_slot, key_label, rows, section, sign, text, theme,
};

/// One line: what is done, and the key that does it.
fn line(key: impl Bundle, action: &str) -> impl Bundle {
    let node = Node {
        width: percent(100),
        min_height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(theme::S3),
        padding: UiRect::horizontal(px(theme::INSET)),
        ..default()
    };
    let said = entry(None::<Icon>, action, Role::Small, Tone::Muted);
    (node, children![said, cell(theme::VALUE_CLUSTER, key)])
}

/// One line for a rebindable action, whose key follows the settings.
fn bound(bind: Bind) -> impl Bundle {
    line(value(Field::Key(bind), Role::Small), bind.label())
}

/// One line for something that cannot be rebound.
fn fixed(key: &str, action: &str) -> impl Bundle {
    line(text(key, Role::Small, theme::TEXT), action)
}

/// One line for keys that cannot be rebound, named as the layout of the player prints them.
fn kept((keys, action): (&'static [KeyCode], &'static str)) -> impl Bundle {
    line(key_label(named(keys), Role::Small, theme::TEXT), action)
}

/// What the mouse and held keys do on foot, which no row can rebind.
pub(super) const FOOT_FIXED: [(&str, &str); 11] = [
    ("Mouse", "Look around"),
    ("Left mouse", "Swing, stab, fire"),
    ("Left mouse held", "Break, dig, chop"),
    ("Right mouse", "Use, place, guard, aim, throw"),
    ("Middle mouse", "Lock on"),
    ("Wheel", "Hotbar slot"),
    ("Wheel in air", "Zoom camera"),
    ("Ctrl + drop", "Drop the stack"),
    ("Jump in air", "Spread or fold"),
    ("Sprint, fall", "Boots brake"),
    ("Sprint, wings", "Boost"),
];

/// What the mouse does in the ship.
pub(super) const SHIP_FIXED: [(&str, &str); 2] =
    [("Mouse", "Look around"), ("Wheel", "Zoom camera")];

/// The keys of one half of the reference: the mouse and held keys, the keys that cannot be
/// rebound, then the actions.
type Half = (
    &'static [(&'static str, &'static str)],
    &'static [(&'static [KeyCode], &'static str)],
    &'static [Bind],
);

/// The lines of one half of the reference: the fixed lines, the kept keys, the rebindable ones,
/// then the two keys that work everywhere.
fn lines((fixed_lines, keys, binds): Half) -> impl Bundle {
    Children::spawn((
        SpawnIter(fixed_lines.iter().map(|(key, action)| fixed(key, action))),
        SpawnIter(keys.iter().copied().map(kept)),
        SpawnIter(binds.iter().copied().map(bound)),
        Spawn(fixed("F1", "Hide interface")),
        Spawn(fixed("Esc", "Pause, go back")),
    ))
}

/// Help tab: the controls on foot, then those of the ship.
pub fn help(active: Tab) -> impl Bundle {
    let foot = (rows(), lines((&FOOT_FIXED, &FOOT_KEYS, &Bind::FOOT)));
    let ship = (rows(), lines((&SHIP_FIXED, &[], &Bind::SHIP)));
    let content = children![
        section(sign::ON_FOOT, "On foot", foot),
        section(Icon::ShipParked, "In the ship", ship),
    ];
    page(Tab::Help, active, content)
}

/// One line of the pause page: what is done, which wraps in a narrow column, and its key as it
/// is printed now.
fn here_line(key: String, action: &'static str) -> impl Bundle {
    let node = Node {
        width: percent(100),
        min_height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(theme::S3),
        padding: UiRect::horizontal(px(theme::INSET)),
        ..default()
    };
    let named = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        min_width: px(0),
        ..default()
    };
    let said = (
        named,
        children![
            icon_slot(None, Tone::Muted),
            text(action, Role::Small, theme::TEXT_2)
        ],
    );
    let printed = (text(key, Role::Small, theme::TEXT), TextLayout::no_wrap());
    (node, children![said, cell(theme::VALUE_WIDTH, printed)])
}

/// The controls of where the player is, for the pause page: the keys in the ship while
/// `seated`, those on foot otherwise, each as `settings` and `labels` print it now.
pub fn controls_here(seated: bool, settings: &Settings, labels: &KeyLabels) -> impl Bundle {
    let (symbol, title, (fixed_lines, keys, binds)): (Icon, &str, Half) = match seated {
        true => (
            Icon::ShipParked,
            "Controls in the ship",
            (&SHIP_FIXED, &[], &Bind::SHIP),
        ),
        false => (
            sign::ON_FOOT,
            "Controls on foot",
            (&FOOT_FIXED, &FOOT_KEYS, &Bind::FOOT),
        ),
    };
    let fixed_keys = fixed_lines
        .iter()
        .map(|(key, action)| (key.to_string(), *action));
    let kept_keys = keys.iter().map(|(keys, action)| {
        let printed = named(keys).words(&settings.controls.keys, labels);
        (printed, *action)
    });
    let bound_keys = binds
        .iter()
        .map(|bind| (display(settings, labels, Field::Key(*bind)), bind.label()));
    let all: Vec<(String, &'static str)> = fixed_keys.chain(kept_keys).chain(bound_keys).collect();
    let lines = SpawnIter(all.into_iter().map(|(key, action)| here_line(key, action)));
    section(symbol, title, (rows(), Children::spawn(lines)))
}
