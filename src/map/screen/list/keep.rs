//! Keeps the rows of the list in place. A row is built once and lives as long as its entry
//! does: while the list shows the same entries, in the same order, with the same signs, only
//! the words of a row that changed are written again, such as a distance or a name being
//! typed. Rows are built anew only when an entry comes, goes or moves, so the fill of the
//! selected row and of the row under the pointer never drop for a frame.

use bevy::prelude::*;

use super::spawn;
use crate::map::screen::entries::Entry;
use crate::map::screen::faces::{Face, faces};
use crate::map::screen::frame::ListBody;
use crate::map::screen::measure::{clipped, name_room};
use crate::map::screen::source::Source;
use crate::ui::theme;

/// Seconds between two refreshes of what changes on its own: the distances and the players.
const REFRESH: f32 = 0.5;

/// Which words of a row a text shows, by the place of its entry in the list.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// The name of the entry.
    Title(usize),
    /// The fact at the right end of the row.
    Fact(usize),
}

/// Returns the words `said` shows for `face`: its name, cut to the room its fact leaves in the
/// row, or its fact.
pub fn words(face: &Face, said: Said) -> String {
    let inset = [0.0, theme::S3][usize::from(face.inset)];
    match said {
        Said::Title(_) => clipped(&face.title, name_room(face.fact.chars().count(), inset)),
        Said::Fact(_) => face.fact.clone(),
    }
}

/// Returns true when `now` shows the same rows as `last`: the same entries in the same order,
/// with the same icons, discs and insets, and the same headings and sentences. The names and
/// the facts of the rows may differ: they are written in place.
pub fn same_rows(last: &[Face], now: &[Face]) -> bool {
    let same = |(a, b): (&Face, &Face)| {
        let worded = matches!(a.entry, Entry::Head(_) | Entry::Empty(_));
        let sign = (a.icon, a.disc, a.inset) == (b.icon, b.disc, b.inset);
        a.entry == b.entry && sign && (!worded || a.title == b.title)
    };
    last.len() == now.len() && last.iter().zip(now).all(same)
}

/// The texts of the rows, by the words they show.
type Texts<'w, 's> = Query<'w, 's, (&'static Said, &'static mut Text)>;

/// Writes the names and the facts of `now` into the texts of the rows, each only when it
/// differs from what it shows.
fn rewrite(now: &[Face], texts: &mut Texts) {
    for (said, mut text) in texts {
        let (Said::Title(index) | Said::Fact(index)) = *said;
        if let Some(face) = now.get(index) {
            text.set_if_neq(Text(words(face, *said)));
        }
    }
}

/// Returns true when the list may have changed: the rows, the pins, the level or what is
/// typed changed, [`REFRESH`] seconds went by `since` the last look, or the screen was just
/// spawned.
fn due(source: &Source, since: f32, fresh: bool) -> bool {
    let moved = source.board.is_changed() || source.places.is_changed();
    let turned = source.level.is_changed() || source.typing.is_changed();
    moved || turned || since >= REFRESH || fresh
}

/// The column of the list, whether it was just spawned, and the texts of its rows.
type Parts<'w, 's> = (
    Query<'w, 's, Entity, With<ListBody>>,
    Query<'w, 's, (), Added<ListBody>>,
    Texts<'w, 's>,
);

/// Writes the list when it may have changed, see [`due`]. Rows that stay are written in
/// place, see [`same_rows`]; the rows are built anew only when an entry came, went or moved,
/// or when the screen was just spawned.
pub fn write(
    source: Source,
    time: Res<Time>,
    (bodies, fresh, mut texts): Parts,
    mut commands: Commands,
    (mut last, mut since): (Local<Vec<Face>>, Local<f32>),
) {
    *since += time.delta_secs();
    if !due(&source, *since, !fresh.is_empty()) {
        return;
    }
    *since = 0.0;
    let now = faces(&source);
    let Some(body) = bodies.iter().next() else {
        return;
    };
    if fresh.is_empty() && same_rows(&last, &now) {
        rewrite(&now, &mut texts);
    } else {
        commands.entity(body).despawn_children();
        commands
            .entity(body)
            .with_children(|list| now.iter().enumerate().for_each(|row| spawn(list, row)));
    }
    *last = now;
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;
