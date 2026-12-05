//! The list on the left of the map: every body of the level, then where the player, home and
//! the ship are, the pins and the players. Each entry is a row as high as a control. The
//! selected one carries the selection fill, and the body under the pointer on the map is
//! tinted here too, as a row under the pointer tints its body on the map.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::desk::Desk;
use super::entries::{Entry, chosen};
use super::faces::{Face, faces};
use super::frame::ListBody;
use super::measure::{ROW, clipped, name_room};
use super::source::Source;
use crate::ui::{
    KeyWords, Line, Reveal, Role, Selected, caps, frame, label, picture, spacer, theme,
};

/// Seconds between two refreshes of what changes on its own: the distances and the players.
const REFRESH: f32 = 0.5;

/// Marks the row of an entry, a button that selects it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryButton(pub Entry);

/// Marks the tint of the row of an entry, lit while its body is under the pointer on the map.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wash(pub Entry);

/// Returns the node of a row of the list, set in by `inset` pixels.
fn row_node(inset: f32) -> Node {
    Node {
        width: percent(100),
        height: px(ROW),
        flex_shrink: 0.0,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::left(px(theme::S2 + inset)).with_right(px(theme::S2)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    }
}

/// Returns the tint of the row of `entry`: a fill over the whole row, under its words, that
/// the pointer goes through.
fn wash(entry: Entry) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    (
        Wash(entry),
        node,
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    )
}

/// Width in pixels of the disc of a body in its row.
const DISC: f32 = 12.0;

/// Spawns what stands at the start of the row of `face`: the disc of a body in its colour, in
/// a box as wide as an icon so the names stay in line, or else its icon.
fn sign(row: &mut ChildSpawnerCommands, face: &Face) {
    let Some(color) = face.disc else {
        let (icon, paint) = face.icon.unzip();
        row.spawn(picture(icon, paint.unwrap_or(theme::TEXT), theme::ICON));
        return;
    };
    let slot = Node {
        width: px(theme::ICON),
        height: px(theme::ICON),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let disc = Node {
        width: px(DISC),
        height: px(DISC),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    row.spawn((slot, children![(disc, BackgroundColor(color))]));
}

/// Spawns the row of the entry `face` shows under `list`: its disc or its icon, its name,
/// which ends in an ellipsis when the row is too narrow for it, and its fact at the right end.
fn entry(list: &mut ChildSpawnerCommands, face: &Face) {
    let name = Node {
        flex_shrink: 1.0,
        min_width: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    let inset = [0.0, theme::S3][usize::from(face.inset)];
    let title = clipped(&face.title, name_room(face.fact.chars().count(), inset));
    let node = row_node(inset);
    let row = (
        EntryButton(face.entry),
        frame(),
        Selected(false),
        Line(Role::Small),
        node,
    );
    list.spawn(row).with_children(|row| {
        row.spawn(wash(face.entry));
        sign(row, face);
        row.spawn((name, children![label(title, Role::Small, theme::TEXT)]));
        row.spawn(spacer());
        row.spawn(label(face.fact.clone(), Role::Small, theme::TEXT));
    });
}

/// Spawns what `face` shows under `list`: a heading, the sentence of an empty group, or the
/// row of an entry.
fn spawn(list: &mut ChildSpawnerCommands, face: &Face) {
    match face.entry {
        Entry::Head(_) => {
            let node = Node {
                margin: UiRect::top(px(theme::S2)),
                ..row_node(0.0)
            };
            list.spawn((Line(Role::Small), node, children![caps(&face.title)]));
        }
        Entry::Empty(_) => {
            let node = Node {
                width: percent(100),
                padding: UiRect::axes(px(theme::S2), px(theme::S1)),
                ..default()
            };
            list.spawn((node, KeyWords::words(face.title.clone(), theme::TEXT)));
        }
        _ => entry(list, face),
    }
}

/// Writes the list when its entries changed: when the rows, the pins, the level or what is
/// typed changed, twice a second for the distances, and when the screen was just spawned.
pub(super) fn write(
    source: Source,
    time: Res<Time>,
    (bodies, fresh): (Query<Entity, With<ListBody>>, Query<(), Added<ListBody>>),
    mut commands: Commands,
    (mut last, mut since): (Local<Vec<Face>>, Local<f32>),
) {
    *since += time.delta_secs();
    let moved = source.board.is_changed() || source.places.is_changed();
    let turned = source.level.is_changed() || source.typing.is_changed();
    if !(moved || turned || *since >= REFRESH || !fresh.is_empty()) {
        return;
    }
    *since = 0.0;
    let now = faces(&source);
    let Some(body) = bodies
        .iter()
        .next()
        .filter(|_| *last != now || !fresh.is_empty())
    else {
        return;
    };
    commands.entity(body).despawn_children();
    commands.entity(body).with_children(|list| {
        for face in &now {
            spawn(list, face);
        }
    });
    *last = now;
}

/// The rows and their tints.
type Rows<'w, 's> = (
    Query<'w, 's, (Entity, &'static EntryButton, &'static mut Selected)>,
    Query<'w, 's, (&'static Wash, &'static mut BackgroundColor), Without<EntryButton>>,
);

/// Shows the selection and the body under the pointer in the list: the selected row carries
/// the selection fill and comes into view when the selection moved, and the row of the body
/// under the pointer on the map is tinted.
pub(super) fn show(
    source: Source,
    (mut rows, mut washes): Rows,
    mut commands: Commands,
    mut last: Local<Option<Entry>>,
) {
    let now = chosen(
        source.desk.pick,
        source.board.cursor,
        source.places.selected,
    );
    for (row, EntryButton(entry), mut selected) in &mut rows {
        let on = now == Some(*entry);
        selected.set_if_neq(Selected(on));
        if on && *last != now {
            commands.entity(row).insert(Reveal);
        }
    }
    *last = now;
    let hover = source.desk.hover.map(Entry::Row);
    for (Wash(entry), mut fill) in &mut washes {
        let tint = [Color::NONE, theme::HOVER][usize::from(hover == Some(*entry))];
        fill.set_if_neq(BackgroundColor(tint));
    }
}

/// Notes the row of the list under the pointer, so the map can light its body, and forgets it
/// when the pointer leaves.
pub(super) fn hover(
    rows: Query<(&EntryButton, &Hovered), Changed<Hovered>>,
    mut desk: ResMut<Desk>,
) {
    for (EntryButton(entry), hovered) in &rows {
        let Entry::Row(index) = *entry else {
            continue;
        };
        match (hovered.get(), desk.hover == Some(index)) {
            (true, false) => desk.hover = Some(index),
            (false, true) => desk.hover = None,
            _ => {}
        }
    }
}
