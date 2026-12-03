//! The controls reference: every action on foot and in the ship with its current key. Its lines
//! are laid out as the rows of the other tabs are: the action on the label line, the key at the
//! left of the value zone.

use bevy::prelude::*;

use super::Tab;
use super::field::{Bind, Field};
use super::fixed::{FOOT_HELD, FOOT_KEYS, named};
use super::pages::page;
use super::rows::value;
use crate::settings::{Keymap, Settings};
use crate::ui::{
    Icon, KeyLine, KeySlot, Role, Tone, cell, entry, icon_slot, key_cap, rows, section, sign, text,
    theme,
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

/// One line for keys that cannot be rebound, or a bound key that does more, each in a keycap
/// named as the layout of the player prints it.
fn kept((keys, action): (KeyLine, &str)) -> impl Bundle {
    line(key_cap(keys), action)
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

/// The bound keys that do more on foot, with what they do.
type Held = [(fn(&Keymap) -> KeyCode, &'static str)];

/// The keys of one half of the reference: the mouse, the bound keys that do more, the keys that
/// cannot be rebound, then the actions.
type Half = (
    &'static [(&'static str, &'static str)],
    &'static Held,
    &'static [(&'static [KeyCode], &'static str)],
    &'static [Bind],
);

/// The keys that work everywhere, with what they do.
const EVERYWHERE: [(&str, &str); 2] = [("F1", "Hide interface"), ("Esc", "Pause, go back")];

/// Returns the lines of the keys of `half` that no row rebinds, each key as a key line.
fn fixed_lines((mouse, held, keys, _): Half) -> Vec<(KeyLine, &'static str)> {
    let mouse = mouse.iter().map(|(key, does)| (KeyLine::from(*key), *does));
    let held = held
        .iter()
        .map(|(of, does)| (KeyLine::new("{}", [KeySlot::Bound(*of)]), *does));
    let keys = keys.iter().map(|(keys, does)| (named(keys), *does));
    mouse.chain(held).chain(keys).collect()
}

/// The lines of one half of the reference: the keys that no row rebinds, the rebindable ones,
/// then the two keys that work everywhere.
fn lines(half: Half) -> impl Bundle {
    let everywhere = EVERYWHERE.map(|(key, does)| (KeyLine::from(key), does));
    Children::spawn((
        SpawnIter(fixed_lines(half).into_iter().map(kept)),
        SpawnIter(half.3.iter().copied().map(bound)),
        SpawnIter(everywhere.into_iter().map(kept)),
    ))
}

/// Help tab: the controls on foot, then those of the ship.
pub fn help(active: Tab) -> impl Bundle {
    let foot = (
        rows(),
        lines((&FOOT_FIXED, &FOOT_HELD, &FOOT_KEYS, &Bind::FOOT)),
    );
    let ship = (rows(), lines((&SHIP_FIXED, &[], &[], &Bind::SHIP)));
    let content = children![
        section(sign::ON_FOOT, "On foot", foot),
        section(Icon::ShipParked, "In the ship", ship),
    ];
    page(Tab::Help, active, content)
}

/// One line of the pause page: what is done, which wraps in a narrow column, and its key in a
/// keycap.
fn here_line(key: KeyLine, action: &'static str) -> impl Bundle {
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
    (
        node,
        children![said, cell(theme::VALUE_WIDTH, key_cap(key))],
    )
}

/// The controls of where the player is, for the pause page: the keys in the ship while
/// `seated`, those on foot otherwise, each with the key `settings` binds it to now.
pub fn controls_here(seated: bool, settings: &Settings) -> impl Bundle {
    let (symbol, title, half): (Icon, &str, Half) = match seated {
        true => (
            Icon::ShipParked,
            "Controls in the ship",
            (&SHIP_FIXED, &[], &[], &Bind::SHIP),
        ),
        false => (
            sign::ON_FOOT,
            "Controls on foot",
            (&FOOT_FIXED, &FOOT_HELD, &FOOT_KEYS, &Bind::FOOT),
        ),
    };
    let keys = &settings.controls.keys;
    let bound = half
        .3
        .iter()
        .map(|bind| (KeyLine::from(bind.key(keys)), bind.label()));
    let all: Vec<(KeyLine, &'static str)> = fixed_lines(half).into_iter().chain(bound).collect();
    let lines = SpawnIter(all.into_iter().map(|(key, action)| here_line(key, action)));
    section(symbol, title, (rows(), Children::spawn(lines)))
}
