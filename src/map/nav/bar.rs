//! The path over the map: the levels from the universe down to the one shown, each a button
//! that jumps to its level but the last. Backspace goes up one level, to the part of the path
//! before the last.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::Place;
use super::go::Nav;
use crate::computer::Typing;
use crate::ui::{Role, Tip, Tone, frame, label, theme};
use crate::universe::Universe;

/// Marks the row the parts of the path are written in.
#[derive(Component)]
pub struct Parts;

/// A part of the path, which jumps to its level.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crumb(pub Place);

/// The node of a small button of the path.
fn button_node() -> Node {
    Node {
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(theme::GAP_XS), px(theme::GAP_XS)),
        ..default()
    }
}

/// The path over the map, empty until [`write`] fills it. It keeps its height while empty.
pub fn path() -> impl Bundle {
    (
        Parts,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(theme::GAP_XS),
            min_height: px(theme::ROW_COMPACT),
            ..default()
        },
    )
}

/// Returns one part of the path: a button for a level above the one shown, plain words for it.
fn part(commands: &mut ChildSpawnerCommands, place: Place, name: String, last: bool) {
    if last {
        commands.spawn(label(name, Role::Small, Tone::Plain));
        return;
    }
    let words = label(name, Role::Small, Tone::Muted);
    commands.spawn((
        Crumb(place),
        frame(),
        Tip("Jump to this level"),
        button_node(),
        children![words],
    ));
    commands.spawn(label(">", Role::Small, Tone::Muted));
}

/// Writes the path again when the level shown changes.
pub(super) fn write(
    (nav, universe): (Nav, Option<Res<Universe>>),
    rows: Query<Entity, With<Parts>>,
    mut commands: Commands,
    mut last: Local<Option<(Place, Entity)>>,
) {
    let (Some(universe), Some(row)) = (universe, rows.iter().next()) else {
        return;
    };
    let here = nav.here();
    if *last == Some((here, row)) {
        return;
    }
    *last = Some((here, row));
    let path = here.path();
    commands
        .entity(row)
        .despawn_children()
        .with_children(|row| {
            for (at, place) in path.iter().enumerate() {
                part(row, *place, place.name(&universe), at + 1 == path.len());
            }
        });
}

/// The key that goes up one level.
pub const BACK_KEY: KeyCode = KeyCode::Backspace;

/// Goes up one level on [`BACK_KEY`], unless something is typed.
pub(super) fn back_key(keys: Res<ButtonInput<KeyCode>>, typing: Res<Typing>, mut nav: Nav) {
    if keys.just_pressed(BACK_KEY) && typing.is_off() {
        nav.up();
    }
}

/// Goes to the level of a part of the path clicked.
pub(super) fn on_press(event: On<Activate>, buttons: Query<&Crumb>, mut nav: Nav) {
    if let Ok(Crumb(place)) = buttons.get(event.entity) {
        nav.enter(*place);
    }
}
