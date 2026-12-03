//! Text that names keys, laid out as words and keycaps. A key in the text is marked with
//! [`super::mark`]. A [`KeyWords`] row is rebuilt from its text whenever the text changes, so a
//! writer only sets the words.

use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;

use super::key_face;
use super::parse::{Piece, pieces};
use crate::settings::{KeyLabels, Keymap};
use crate::ui::KeyLine;
use crate::ui::line::Line;
use crate::ui::role::{Role, stand};
use crate::ui::style::Tone;
use crate::ui::text::label;
use crate::ui::theme;

/// How a [`KeyWords`] reads the text outside its marks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Said {
    /// A line of keys: every name outside the marks is a key too, joined by a few words, as in
    /// "K or Esc" or "Up Down".
    Keys,
    /// A sentence in the colour given: the text outside the marks is words.
    Words(Color),
}

/// A row of small text and keycaps, built from `said` and rebuilt when it changes. A system that
/// writes the words at run time spawns it bare, with no `KeyLine`, and sets it whole.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(on_add = flow)]
#[require(Node)]
pub struct KeyWords {
    /// The text, each key marked with [`super::mark`].
    pub said: String,
    /// How the text outside the marks reads.
    pub read: Said,
}

impl KeyWords {
    /// Returns a line of keys.
    pub fn keys(said: impl Into<String>) -> Self {
        Self {
            said: said.into(),
            read: Said::Keys,
        }
    }

    /// Returns a sentence in `colour`.
    pub fn words(said: impl Into<String>, colour: Color) -> Self {
        Self {
            said: said.into(),
            read: Said::Words(colour),
        }
    }
}

/// Lays out a new [`KeyWords`] row: its pieces centred across it, a sentence wrapping between
/// its words. In a `ui::Line` of a larger role the row stands on the baseline of the line.
fn flow(mut world: DeferredWorld, context: HookContext) {
    let entity = context.entity;
    let Some(read) = world.get::<KeyWords>(entity).map(|words| words.read) else {
        return;
    };
    let parent = world.get::<ChildOf>(entity).map(ChildOf::parent);
    let line = parent.and_then(|parent| world.get::<Line>(parent).copied());
    let Some(mut node) = world.get_mut::<Node>(entity) else {
        return;
    };
    node.align_items = AlignItems::Center;
    if matches!(read, Said::Words(_)) {
        node.flex_wrap = FlexWrap::Wrap;
        node.row_gap = px(theme::S1);
    }
    let (above, under) = line.map_or((0.0, 0.0), |Line(main)| stand(Role::Small, main));
    if above > 0.0 {
        node.padding.top = px(above);
        node.padding.bottom = px(under);
    }
}

/// Spawns `piece` under `row`, after a gap unless it is the `first` piece or stands against the
/// one before it. Words of a sentence are in its colour, the words of a line of keys follow the
/// button around them.
fn spawn(row: &mut ChildSpawner, piece: Piece, first: bool, read: Said) {
    let (gap, colour) = match read {
        Said::Keys => (theme::S1, theme::TEXT),
        Said::Words(colour) => (theme::S2, colour),
    };
    let apart = |stuck: bool| Node {
        margin: UiRect::left(px([gap, 0.0][usize::from(first || stuck)])),
        ..default()
    };
    match piece {
        Piece::Cap(name) => row.spawn((key_face(name), apart(false))),
        Piece::Glue(word) => row.spawn((label(word, Role::Small, Tone::Plain), apart(false))),
        Piece::Word(word, stuck) => row.spawn((label(word, Role::Small, colour), apart(stuck))),
    };
}

/// Replaces the pieces under `row` with `parts`, read as `read` says.
fn lay(mut row: EntityWorldMut, parts: Vec<Piece>, read: Said) {
    row.despawn_children();
    row.with_children(|row| {
        for (at, piece) in parts.into_iter().enumerate() {
            spawn(row, piece, at == 0, read);
        }
    });
}

/// Builds again the pieces of every [`KeyWords`] row whose text changed. A row despawned before
/// the commands run is left alone.
pub fn spell(mut commands: Commands, rows: Query<(Entity, &KeyWords), Changed<KeyWords>>) {
    for (row, words) in &rows {
        let read = words.read;
        let parts = pieces(&words.said, read);
        commands
            .entity(row)
            .queue_silenced(move |row: EntityWorldMut| lay(row, parts, read));
    }
}

/// A sentence of small text in `colour` that names keys, each key in a keycap of its own, as
/// in "Press [J] to open your journey". It wraps between its words inside its box, and a
/// rebound key shows its new name.
pub fn key_words(line: impl Into<KeyLine>, colour: Color) -> impl Bundle {
    let line = line.into();
    let said = line.marked(&Keymap::default(), &KeyLabels::default());
    (KeyWords::words(said, colour), line)
}
