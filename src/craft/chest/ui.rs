//! The chest screen, laid out as the pack screen: the bar on top with Close, then the chest and
//! its actions, the pack with its hotbar, and the details of the chosen slot with what can be
//! done to it, each in a frosted column. Its cells are the cells of the pack screen, so the mouse
//! clicks and drags them the same way. The line at the bottom names the three gestures of the
//! mouse no button shows; Quick stack and Sort keep their keys with no cap shown.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::ui_keep::{self, Built};
use super::{ChestCursor, ChestScreen, ChestWorld, OpenChest, ui_detail, ui_drag, ui_ops};
use crate::audio::AudioCue;
use crate::craft::pack::Pack;
use crate::craft::ui::chest_page::{detail_side, heading, page, roomy, side};
use crate::craft::ui::drag::{Pointed, Spot};
use crate::craft::ui::grid::{CELL, COLS, GAP};
use crate::craft::ui::here::Here;
use crate::craft::ui::legend;
use crate::ui::{Icon, Skin, column, pointer_button, scroll_area, strip, theme};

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
    /// The grid of the chest.
    ChestGrid,
    /// The storage grid of the pack.
    PackGrid,
    /// The row of the hotbar.
    Hotbar,
    /// The details of the chosen slot and its buttons.
    Detail,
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
    /// Send the chosen item to the other side, as a Shift click does.
    Send,
    /// Split the chosen stack in two, as a right click does.
    Split,
}

/// Marks the column of the details, hidden on a window too narrow for it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DetailSide;

/// Returns the row of the chest actions: Quick stack and Sort.
fn actions() -> impl Bundle {
    (
        strip(),
        children![
            (
                ChestPress::QuickStack,
                pointer_button(Icon::Pack, "Quick stack", Skin::Glass)
            ),
            (
                ChestPress::Sort,
                pointer_button(Icon::Shuffle, "Sort", Skin::Glass)
            ),
        ],
    )
}

/// Returns the three columns: the chest over its actions, the pack over its hotbar, and the
/// details. A grid scrolls when the window is too low for it.
fn columns() -> impl Bundle {
    let rows = || column(auto(), theme::S2);
    let chest = side(children![
        heading("Chest", ()),
        scroll_area(children![(ChestHolder::ChestGrid, rows())]),
        actions()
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

/// Spawns the chest overlay skeleton on entering [`ChestScreen::Open`].
pub(super) fn spawn(mut commands: Commands) {
    let close = (
        ChestPress::Close,
        pointer_button(Icon::Close, "Close", Skin::Glass),
    );
    let keys = (
        legend::room(),
        children![legend::row(legend::gestures(&MOUSE))],
    );
    let screen = page("Chest", close, columns(), keys);
    commands.spawn((DespawnOnExit(ChestScreen::Open), screen));
}

/// The window and the interface scale, which say whether the details have room.
type Fit<'w, 's> = (
    Option<Single<'w, 's, &'static Window, With<PrimaryWindow>>>,
    Option<Res<'w, UiScale>>,
    Query<'w, 's, &'static mut Node, With<DetailSide>>,
);

/// Shows the column of the details only on a window wide enough for it.
fn fit((window, scale, mut sides): Fit) {
    let scale = scale.map_or(1.0, |scale| scale.0);
    let shown = window.is_none_or(|window| roomy(window.width() / scale));
    let display = [Display::None, Display::Flex][usize::from(shown)];
    for mut node in &mut sides {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Draws the chest grid, the pack grid with as many slots as the pack has and the hotbar when the
/// pack grows or shrinks, and the details of the chosen slot on every change. [`ui_keep::restyle`]
/// draws the cells again in place on any other change.
pub(super) fn paint(
    mut commands: Commands,
    (world, pack, open): (Res<ChestWorld>, Res<Pack>, Res<OpenChest>),
    here: Here,
    holders: Query<(Entity, &ChestHolder, Option<&Built>)>,
    room: Fit,
) {
    fit(room);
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
        let detail = *holder == ChestHolder::Detail;
        if built == Some(&shape) && !detail {
            continue;
        }
        let mut held = commands.entity(entity);
        held.despawn_related::<Children>().insert(shape);
        held.with_children(|p| match detail {
            true => ui_detail::detail(p, seen),
            false => {
                for row in ui_keep::rows(*holder, pack.capacity()) {
                    p.spawn(grid_node.clone())
                        .with_children(|g| ui_keep::fill(g, row.into_iter(), seen));
                }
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
