//! The stones of the card of a planet: which minerals its ground holds, on its rocks or in a
//! seam, read from the tables that place them. The stones the home planet lacks come first,
//! since they are the reason to fly there. One short row shows on the card and the whole list
//! closes it.

use super::detail::Row;
use super::groups::fact;
use crate::craft::pack::mineral_name;
use crate::map::screen::measure::{FACT_GAP, INNER};
use crate::ui::Icon;
use crate::ui::Role;
use crate::ui::theme;
use crate::universe::PlanetRecord;
use crate::world::rocks::{Lode, Mineral};

/// Most characters of small text one line of the detail panel holds, inside its padding.
pub const LINE_CHARS: usize = (INNER / Role::Small.glyph()) as usize;

/// The label of the row of the stones, and the heading of their whole list.
pub const LABEL: &str = "Stones";

/// What the short row writes before the stones the home planet lacks.
pub const NEW: &str = "new: ";

/// Most characters of body text the short row holds after its icon and the gap to its value.
const ROW_CHARS: usize =
    ((INNER - theme::ICON - theme::ICON_GAP - FACT_GAP) / Role::Body.glyph()) as usize;

/// Most characters the value of the short row holds, so that it stays on the row of its
/// label: what the row holds less its label and one character to spare.
pub const VALUE_CHARS: usize = ROW_CHARS - LABEL.len() - 1;

/// Most characters of one line of the whole list, which wraps on two lines of the panel at most.
pub const LIST_CHARS: usize = LINE_CHARS + LINE_CHARS / 2;

/// Returns the stones the world of `record` holds and the world of `home` lacks, then those both
/// hold, each in the order of [`Mineral::ALL`].
pub fn sorted(record: &PlanetRecord, home: &PlanetRecord) -> (Vec<Mineral>, Vec<Mineral>) {
    Mineral::ALL
        .into_iter()
        .filter(|stone| stone.lode(record) != Lode::Away)
        .partition(|stone| stone.lode(home) == Lode::Away)
}

/// Returns the names of as many of `stones` as `room` characters hold, the first always, then
/// how many are left out, as in "galena, cobaltite +3".
pub fn short(stones: &[Mineral], room: usize) -> String {
    let mut words = String::new();
    for (at, stone) in stones.iter().enumerate() {
        let name = mineral_name(*stone);
        let left = stones.len() - at - 1;
        let tail = [0, format!(" +{left}").len()][usize::from(left > 0)];
        if at > 0 && words.len() + 2 + name.len() + tail > room {
            return format!("{words} +{}", stones.len() - at);
        }
        words.push_str(["", ", "][usize::from(at > 0)]);
        words.push_str(name);
    }
    words
}

/// Returns the short row of the stones of `record` against `home`: the stones home lacks after
/// [`NEW`], which a first name too long for the row drops, or the stones of the world when
/// home has them all. Nothing for a world with no ground.
pub fn row(record: &PlanetRecord, home: &PlanetRecord) -> Option<Row> {
    let (new, same) = sorted(record, home);
    let fresh = format!("{NEW}{}", short(&new, VALUE_CHARS - NEW.len()));
    let value = match (new.is_empty(), same.is_empty()) {
        (false, _) if fresh.len() <= VALUE_CHARS => fresh,
        (false, _) => short(&new, VALUE_CHARS),
        (true, false) => short(&same, VALUE_CHARS),
        (true, true) => return None,
    };
    Some(fact(Icon::Terrain, LABEL, value))
}

/// Returns the names of `stones` after `lead`, in lines of [`LIST_CHARS`] characters at most.
fn wrapped(lead: &str, stones: &[Mineral]) -> Vec<Row> {
    let mut lines: Vec<String> = Vec::new();
    for stone in stones {
        let name = mineral_name(*stone);
        match lines.last_mut() {
            Some(line) if line.len() + 2 + name.len() <= LIST_CHARS => {
                line.push_str(", ");
                line.push_str(name);
            }
            Some(_) => lines.push(name.to_string()),
            None => lines.push(format!("{lead}{name}")),
        }
    }
    lines.into_iter().map(Row::Meaning).collect()
}

/// Returns the whole list of the stones of `record` against `home`, for the end of the card: a
/// heading, the stones home lacks, then those it has too. Nothing for a world with no ground.
pub fn full(record: &PlanetRecord, home: &PlanetRecord) -> Vec<Row> {
    let (new, same) = sorted(record, home);
    if new.is_empty() && same.is_empty() {
        return Vec::new();
    }
    let shared = ["At home too: ", "Found here: "][usize::from(record == home)];
    let lines = wrapped("Not at home: ", &new)
        .into_iter()
        .chain(wrapped(shared, &same));
    [Row::Heading(Icon::Terrain, LABEL)]
        .into_iter()
        .chain(lines)
        .collect()
}
