//! The chest screen, laid out as the pack screen: the bar on top with Close, then the chest and
//! its actions, the pack with its hotbar, and the details of the chosen slot with what can be
//! done to it, each in a frosted column. Its cells are the cells of the pack screen, so the mouse
//! clicks and drags them the same way. The line at the bottom names the three gestures of the
//! mouse no button shows; Quick stack and Sort keep their keys with no cap shown. The hold of a
//! ship is shown the same way, its cargo in place of the chest and its mounts under it.

use abstractions_net::chest::PlacedProp;
use bevy::prelude::*;

use super::ui_hold::{self, Budgets};
use super::ui_keep::{self, Built};
use super::{ChestScreen, ChestWorld, OpenChest, hold, ui_detail};
use crate::craft::pack::Pack;
use crate::craft::ui::chest_page::{DetailSide, detail_side, heading, page, side, stored_words};
use crate::craft::ui::grid::{CELL, COLS, GAP};
use crate::craft::ui::here::Here;
use crate::craft::ui::legend;
use crate::ui::{Icon, Role, Skin, Tip, column, label, pointer_button, scroll_area, strip, theme};

/// What the mouse does on the cells of the chest screen that no button shows, as its line of keys
/// says it: the deed, then the gesture. A Shift click sends an item to the other side.
pub(super) const MOUSE: [(&str, &str); 3] = [
    ("Move", "Drag"),
    ("Half", "Right drag"),
    ("Send across", "Shift click"),
];

/// The parts of the chest screen drawn again when the chest, the pack or the chosen slot change.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestHolder {
    /// The grid of the chest, or the cargo of a hold.
    ChestGrid,
    /// The mounts of a hold.
    Mounts,
    /// The storage grid of the pack.
    PackGrid,
    /// The row of the hotbar.
    Hotbar,
    /// The details of the chosen slot and its buttons.
    Detail,
}

/// The action buttons of the chest screen. `ui_keys` runs them from the pointer, and Quick stack
/// and Sort from their keys as well.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChestPress {
    /// Deposit matching pack stacks into the open chest.
    QuickStack,
    /// Compact and sort slots inside the open chest.
    Sort,
    /// Close the chest overlay.
    Close,
    /// Send the chosen item to the other side, as a Shift click does.
    Send,
    /// Split the chosen stack in two, as a right click does.
    Split,
}

/// Marks the words beside the heading of the chest that say how full it is.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stored;

/// Returns the end of the heading of the chest: how full it is, then Sort, as the pack shows its
/// count and Sort over its grid.
fn stored_and_sort() -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S3),
        ..default()
    };
    let sort = (
        ChestPress::Sort,
        pointer_button(Icon::Shuffle, "Sort", Skin::Glass),
    );
    (
        row,
        children![(Stored, label("", Role::Small, theme::TEXT_2)), sort],
    )
}

/// Returns the row under the chest: Quick stack, named by its tooltip.
fn actions() -> impl Bundle {
    let stack = (
        ChestPress::QuickStack,
        Tip("Put the stacks the chest already holds into it"),
        pointer_button(Icon::Pack, "Quick stack", Skin::Glass),
    );
    (strip(), children![stack])
}

/// Returns the three columns: the chest or the hold over its actions and the mounts of a hold,
/// the pack over its hotbar, and the details. A grid scrolls when the window is too low for it.
fn columns(prop: Option<&PlacedProp>) -> impl Bundle {
    let rows = || column(auto(), theme::S2);
    let chest = side(children![
        heading(ui_hold::title(prop), stored_and_sort()),
        scroll_area(children![(ChestHolder::ChestGrid, rows())]),
        actions(),
        ui_hold::mounts(ui_hold::is_hold(prop))
    ]);
    let pack = side(children![
        heading("Pack", ()),
        scroll_area(children![(ChestHolder::PackGrid, rows())]),
        heading("Hotbar", ()),
        (ChestHolder::Hotbar, rows())
    ]);
    let facts = (ChestHolder::Detail, column(percent(100), theme::S2));
    let detail = (
        DetailSide,
        detail_side(children![scroll_area(children![facts])]),
    );
    children![chest, pack, detail]
}

/// Spawns the chest overlay skeleton on entering [`ChestScreen::Open`], titled for the chest or
/// the hold that is open.
pub(super) fn spawn(mut commands: Commands, world: Res<ChestWorld>, open: Res<OpenChest>) {
    let prop = open.id.and_then(|id| world.chests.find(id));
    let close = (
        ChestPress::Close,
        pointer_button(Icon::Close, "Close", Skin::Glass),
    );
    let keys = (
        legend::room(),
        children![legend::row(legend::gestures(&MOUSE))],
    );
    let screen = page(ui_hold::title(prop), close, columns(prop), keys);
    commands.spawn((DespawnOnExit(ChestScreen::Open), screen));
}

/// Returns how many cells the cargo of `prop` shows: every slot of a chest, the open cargo slots
/// of a hold.
fn cargo_cells(prop: Option<&PlacedProp>) -> usize {
    prop.map_or(0, hold::room)
}

/// Writes how full the open chest or the cargo of the open hold `prop` is into the words beside
/// its heading.
fn write_stored(
    prop: Option<&PlacedProp>,
    stored: &mut Query<&mut Text, (With<Stored>, Without<Budgets>)>,
) {
    let room = cargo_cells(prop);
    let used = prop.map_or(0, |prop| prop.slots.iter().take(room).flatten().count());
    for mut words in stored.iter_mut() {
        words.0 = stored_words(used, room);
    }
}

/// The words of the chest screen drawn again on a change: how full it is, and the budgets of a
/// hold.
type Words<'w, 's> = (
    Query<'w, 's, &'static mut Text, (With<Stored>, Without<Budgets>)>,
    Query<'w, 's, &'static mut Text, (With<Budgets>, Without<Stored>)>,
);

/// Draws the chest grid, the pack grid with as many slots as the pack has and the hotbar when the
/// pack grows or shrinks, how full the chest is and the details of the chosen slot on every
/// change. [`ui_keep::restyle`] draws the cells again in place on any other change.
pub(super) fn paint(
    mut commands: Commands,
    (world, pack, open): (Res<ChestWorld>, Res<Pack>, Res<OpenChest>),
    here: Here,
    holders: Query<(Entity, &ChestHolder, Option<&Built>)>,
    (mut stored, mut budgets): Words,
) {
    let prop = open.id.and_then(|id| world.chests.find(id));
    write_stored(prop, &mut stored);
    ui_hold::write_budgets(prop, &mut budgets);
    let place = here.place();
    let seen = (prop, &*pack, &place, open.selected);
    let shape = Built(pack.capacity(), cargo_cells(prop));
    let grid_node = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(COLS as u16, CELL),
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    };
    for (entity, holder, built) in &holders {
        let detail = *holder == ChestHolder::Detail;
        if built == Some(&shape) && !detail {
            continue;
        }
        let mut held = commands.entity(entity);
        held.despawn_related::<Children>().insert(shape);
        held.with_children(|p| match detail {
            true => ui_detail::detail(p, seen),
            false => {
                for row in ui_keep::rows(*holder, pack.capacity(), prop) {
                    p.spawn(grid_node.clone())
                        .with_children(|g| ui_keep::fill(g, row.into_iter(), seen));
                }
            }
        });
    }
}
