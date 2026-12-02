//! The chest screen: the grid of the chest above, the grid of the pack and the hotbar below. Its
//! cells are the cells of the pack screen, so the mouse clicks and drags them the same way.

use abstractions_net::chest::{CHEST_SLOTS, ITEM_STACK, PlacedProp};
use abstractions_net::wire::ChestAct;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{ChestCursor, ChestScreen, ChestWorld, OpenChest, codec, ui_drag, ui_ops};
use crate::audio::AudioCue;
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::craft::ui::drag::{Pointed, Spot};
use crate::craft::ui::grid::{CELL, COLS, Face, GAP, cell, face};
use crate::craft::ui::here::Here;
use crate::ui::{
    Icon, Tone, action, back, heading, label, page, page_body, page_foot, page_head, page_title,
    strip, theme,
};

/// Dynamic container sections rebuilt when chest or pack state changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestHolder {
    /// The grid of the chest.
    ChestGrid,
    /// The grid of the pack, then the row of the hotbar.
    PackGrid,
}

/// The action buttons of the chest screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestPress {
    /// Deposit matching pack stacks into the open chest.
    QuickStack,
    /// Compact and sort slots inside the open chest.
    Sort,
    /// Close the chest overlay.
    Close,
}

/// Spawns the dual-grid chest overlay skeleton on entering [`ChestScreen::Open`].
pub(super) fn spawn(mut commands: Commands) {
    let head = page_head(children![page_title("Chest")]);
    let actions = (
        strip(),
        children![
            (
                ChestPress::QuickStack,
                action(Icon::Pack, "Quick Stack", "Q", Tone::Plain)
            ),
            (
                ChestPress::Sort,
                action(Icon::Workshop, "Sort", "R", Tone::Plain)
            ),
        ],
    );
    let col = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    let hint = label(
        "Drag moves an item. Right drag takes half a stack. Shift click sends it across.",
        theme::FONT_SMALL,
        Tone::Muted,
    );
    let body = (
        page_body(FlexDirection::Column),
        children![
            heading("Chest Storage"),
            (ChestHolder::ChestGrid, col.clone()),
            actions,
            heading("Pack & Hotbar"),
            (ChestHolder::PackGrid, col),
            hint,
        ],
    );
    let foot = page_foot(children![(ChestPress::Close, back("Close"))]);
    commands.spawn((DespawnOnExit(ChestScreen::Open), page(head, body, foot)));
}

/// Spawns the cells of the chest into `grid`, one per slot it has.
fn fill_chest(
    grid: &mut ChildSpawnerCommands,
    prop: Option<&PlacedProp>,
    selected: Option<ChestCursor>,
) {
    for idx in 0..CHEST_SLOTS {
        let item = prop.and_then(|p| p.slots.get(idx)).and_then(Option::as_ref);
        let badge = item
            .filter(|i| i.kind == ITEM_STACK)
            .map(|i| (format!("{}", i.count), theme::TEXT));
        let shown = Face {
            preview: item.and_then(codec::preview),
            badge,
            ..default()
        };
        let chosen = selected == Some(ChestCursor::Chest(idx));
        grid.spawn(cell(Spot::Chest(idx), shown, chosen));
    }
}

/// Spawns the cells of the pack slots in `range` into `grid`, drawn as on the pack screen.
fn fill_pack(
    grid: &mut ChildSpawnerCommands,
    (pack, place): (&Pack, &Place),
    range: std::ops::Range<usize>,
    selected: Option<ChestCursor>,
) {
    for idx in range {
        let shown = face(pack, pack.grid[idx].as_ref(), place);
        let chosen = selected == Some(ChestCursor::Pack(idx));
        grid.spawn(cell(Spot::Pack(idx), shown, chosen));
    }
}

/// Draws the chest grid, then the pack grid with as many slots as the pack has and the hotbar
/// under it, when the chest, the pack or the selection changes.
pub(super) fn paint(
    mut commands: Commands,
    (world, pack, open): (Res<ChestWorld>, Res<Pack>, Res<OpenChest>),
    here: Here,
    holders: Query<(Entity, &ChestHolder)>,
) {
    let prop = open.id.and_then(|id| world.chests.find(id));
    let carried = (&*pack, &here.place());
    let stored = BAR_SLOTS..BAR_SLOTS + pack.capacity();
    let grid_node = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(COLS as u16, CELL),
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    };
    for (entity, holder) in &holders {
        let mut held = commands.entity(entity);
        held.despawn_related::<Children>();
        let node = grid_node.clone();
        held.with_children(|p| match holder {
            ChestHolder::ChestGrid => {
                p.spawn(node)
                    .with_children(|g| fill_chest(g, prop, open.selected));
            }
            ChestHolder::PackGrid => {
                p.spawn(node.clone())
                    .with_children(|g| fill_pack(g, carried, stored.clone(), open.selected));
                p.spawn(node)
                    .with_children(|g| fill_pack(g, carried, 0..BAR_SLOTS, open.selected));
            }
        });
    }
}

/// Runs the action buttons of the chest screen.
pub(super) fn on_activate(
    event: On<Activate>,
    presses: Query<&ChestPress>,
    (mut world, mut pack, mut open): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<OpenChest>),
    mut next: ResMut<NextState<ChestScreen>>,
) {
    let Ok(&press) = presses.get(event.entity) else {
        return;
    };
    match (press, open.id) {
        (ChestPress::QuickStack, Some(id)) => {
            ui_ops::quick_stack_all(&mut world, &mut pack, id);
        }
        (ChestPress::Sort, Some(id)) => {
            world.emit(ChestAct::Sort { id });
            open.selected = None;
        }
        (ChestPress::Close, _) => next.set(ChestScreen::Closed),
        _ => {}
    }
}

/// Returns the slot of the chest screen that `spot` is, or nothing for an armor slot.
fn cursor(spot: Spot) -> Option<ChestCursor> {
    match spot {
        Spot::Chest(at) => Some(ChestCursor::Chest(at)),
        Spot::Pack(at) => Some(ChestCursor::Pack(at)),
        Spot::Armor(_) => None,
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
