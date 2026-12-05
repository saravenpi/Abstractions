//! The chest screen: the grid of the chest on the left, the grid of the pack and the hotbar on
//! the right, so both fit a low window. Its cells are the cells of the pack screen, so the mouse clicks and drags them the same way. The
//! legend of its footer names every gesture of the mouse; Quick stack and Sort show their keys
//! on their buttons.

use bevy::prelude::*;

use super::ui_keep::{self, Built};
use super::ui_keys::{SORT_KEY, STACK_KEY};
use super::{ChestCursor, ChestScreen, ChestWorld, OpenChest, ui_drag, ui_ops};
use crate::audio::AudioCue;
use crate::craft::pack::Pack;
use crate::craft::ui::drag::{Pointed, Spot};
use crate::craft::ui::grid::{CELL, COLS, GAP};
use crate::craft::ui::here::Here;
use crate::craft::ui::legend;
use crate::ui::{
    Icon, Tone, action, back, heading, page, page_body, page_foot, page_head, page_title, strip,
    theme,
};

/// What the mouse does on the cells of the chest screen, as its legend shows it: the deed, then
/// the gesture. A Shift click sends an item to the other side, the chest or the pack.
pub(super) const MOUSE: [(&str, &str); 4] = [
    ("Move", "Drag"),
    ("Half", "Right drag"),
    ("Split", "Right click"),
    ("Send across", "Shift click"),
];

/// Dynamic container sections rebuilt when chest or pack state changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestHolder {
    /// The grid of the chest.
    ChestGrid,
    /// The grid of the pack, then the row of the hotbar.
    PackGrid,
}

/// The action buttons of the chest screen. `ui_keys` runs them, from the pointer and from their keys.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestPress {
    /// Deposit matching pack stacks into the open chest.
    QuickStack,
    /// Compact and sort slots inside the open chest.
    Sort,
    /// Close the chest overlay.
    Close,
}

/// Returns the row of the chest actions: Quick stack and Sort, each with its key.
fn actions() -> impl Bundle {
    (
        strip(),
        children![
            (
                ChestPress::QuickStack,
                action(Icon::Pack, "Quick stack", STACK_KEY, Tone::Plain)
            ),
            (
                ChestPress::Sort,
                action(Icon::Shuffle, "Sort", SORT_KEY, Tone::Plain)
            ),
        ],
    )
}

/// Returns the content of the chest screen: the chest and its actions, then the pack beside it,
/// its hotbar set a step apart under its storage.
fn sides() -> impl Bundle {
    let col = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    let chest = children![
        heading("Chest storage"),
        (ChestHolder::ChestGrid, col.clone()),
        actions()
    ];
    let apart = Node {
        row_gap: px(theme::S4),
        ..col.clone()
    };
    let pack = children![heading("Pack and hotbar"), (ChestHolder::PackGrid, apart)];
    (
        page_body(FlexDirection::Row),
        children![(col.clone(), chest), (col, pack)],
    )
}

/// Spawns the chest overlay skeleton on entering [`ChestScreen::Open`].
pub(super) fn spawn(mut commands: Commands) {
    let head = page_head(children![page_title("Chest")]);
    let hints = legend::row(legend::gestures(&MOUSE));
    let foot = page_foot(children![
        (ChestPress::Close, back("Close")),
        (legend::room(), children![hints])
    ]);
    commands.spawn((DespawnOnExit(ChestScreen::Open), page(head, sides(), foot)));
}

/// Draws the chest grid, then the pack grid with as many slots as the pack has and the hotbar
/// under it, when the pack grows or shrinks. [`ui_keep::restyle`] draws their cells again in
/// place on any other change.
pub(super) fn paint(
    mut commands: Commands,
    (world, pack, open): (Res<ChestWorld>, Res<Pack>, Res<OpenChest>),
    here: Here,
    holders: Query<(Entity, &ChestHolder, Option<&Built>)>,
) {
    let prop = open.id.and_then(|id| world.chests.find(id));
    let place = here.place();
    let seen = (prop, &*pack, &place, open.selected);
    let shape = Built(pack.capacity());
    let grid_node = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(COLS as u16, CELL),
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    };
    for (entity, holder, built) in &holders {
        if built == Some(&shape) {
            continue;
        }
        let mut held = commands.entity(entity);
        held.despawn_related::<Children>().insert(shape);
        held.with_children(|p| {
            for row in ui_keep::rows(*holder, pack.capacity()) {
                p.spawn(grid_node.clone())
                    .with_children(|g| ui_keep::fill(g, row.into_iter(), seen));
            }
        });
    }
}

/// Returns the slot of the chest screen that `spot` is, or nothing for a worn slot.
fn cursor(spot: Spot) -> Option<ChestCursor> {
    match spot {
        Spot::Chest(at) => Some(ChestCursor::Chest(at)),
        Spot::Pack(at) => Some(ChestCursor::Pack(at)),
        Spot::Armor(_) | Spot::Back => None,
    }
}

/// Runs what the mouse did to the cells of the chest screen: a click selects then moves, or
/// sends across with Shift, a right click splits a stack, and a drop moves what was dragged.
pub(super) fn pointed(
    mut events: MessageReader<Pointed>,
    keys: Res<ButtonInput<KeyCode>>,
    (mut world, mut pack, mut open): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<OpenChest>),
    mut cues: MessageWriter<AudioCue>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for event in events.read() {
        let (world, pack, open) = (&mut *world, &mut *pack, &mut *open);
        match *event {
            Pointed::Click { at, right } => {
                let Some(at) = cursor(at) else { continue };
                match right {
                    true => ui_ops::split_slot(world, pack, open, at),
                    false => ui_ops::click_slot(world, pack, open, at, shift),
                };
            }
            Pointed::Drop { from, to, half } => {
                let (Some(from), Some(to)) = (cursor(from), cursor(to)) else {
                    continue;
                };
                ui_drag::drop_slot(world, pack, open, (from, to), half);
            }
        }
        cues.write(AudioCue::UiConfirm);
    }
}
