//! What the detail panel says about the one thing selected: a title, a line under it, and its
//! facts as rows of a label and a value under their headings.
//!
//! A world shows every row its record has, whatever the record grows to hold. A world whose
//! system was not visited shows the same rows, so the player sees what there is to learn, with
//! [`UNKNOWN`] in place of each value the computer does not have.

use crate::computer::{Card, Line, Row, Target, card, record};
use crate::map::here::Here;
use crate::universe::{PlanetSpec, Universe};

/// What a fact reads while the computer does not know it.
pub const UNKNOWN: &str = "Unknown: visit to chart";

/// What the panel says with nothing selected on a chart.
pub const NOTHING: &str = "Nothing selected";

/// What the line under [`NOTHING`] says.
pub const PICK_ONE: &str = "Select a place in the list or on the map.";

/// Returns the rows of a world as the panel shows them: every row of `full`, its whole record,
/// with the value of each measure that `known` does not hold replaced by [`UNKNOWN`]. The
/// sentences of `known`, such as what to do to learn more, come last. A meaning drawn from
/// values not known is left out.
pub fn veiled(full: Vec<Row>, known: &[Row]) -> Vec<Row> {
    let have = |wanted: &str| {
        known.iter().find_map(|row| match row {
            Row::Stat { label, .. } if *label == wanted => Some(row.clone()),
            _ => None,
        })
    };
    let blank = |row: Row| match row {
        Row::Stat { icon, label, .. } => Some(have(label).unwrap_or(Row::Stat {
            icon,
            label,
            value: UNKNOWN.to_string(),
            note: String::new(),
        })),
        Row::Heading(..) => Some(row),
        _ => None,
    };
    let notes = known.iter().filter(|row| matches!(row, Row::Note(_)));
    let mut rows: Vec<Row> = full.into_iter().filter_map(blank).collect();
    rows.extend(notes.cloned());
    rows
}

/// Returns `rows` led by the line on life, with the sentence that says what it means after its
/// value: life is the first thing a traveller asks of a world.
pub fn alive(mut rows: Vec<Row>, [life, meaning]: [Row; 2]) -> Vec<Row> {
    let said = match meaning {
        Row::Meaning(words) => words,
        _ => String::new(),
    };
    let first = match life {
        Row::Stat {
            icon, label, value, ..
        } => Row::Stat {
            icon,
            label,
            value,
            note: said,
        },
        other => other,
    };
    rows.insert(0, first);
    rows
}

/// Returns what the panel says about the row `line`: the whole record of `world` for a planet
/// or a moon whose record is known, with its lines on life `life`, every row of its record
/// with [`UNKNOWN`] for one without, and the facts of a star or a galaxy.
pub fn place(
    line: &Line,
    (world, life): (Option<&PlanetSpec>, Option<[Row; 2]>),
    universe: &Universe,
) -> Card {
    let known = card(line, world, universe);
    let rows = match (line.target, world, life) {
        (Target::Body(id), None, _) => {
            let home = universe.planet(universe.home());
            veiled(record(&universe.planet(id), &home), &known.rows)
        }
        (_, _, Some(life)) => alive(known.rows, life),
        _ => known.rows,
    };
    Card { rows, ..known }
}

/// Returns what the panel says about the player, home or the ship, `said` being where it is.
pub fn mark(here: Here, said: String) -> Card {
    Card {
        title: here.face().1.to_string(),
        subtitle: said,
        rows: Vec::new(),
    }
}

/// Returns what the panel says about a pin or a player called `name`, `said` being where it
/// is, with one sentence on what can be done with it.
pub fn named(name: &str, said: String, note: &'static str) -> Card {
    Card {
        title: name.to_string(),
        subtitle: said,
        rows: vec![Row::Note(note)],
    }
}

/// Returns what the panel says with nothing selected on a chart.
pub fn nothing() -> Card {
    Card {
        title: NOTHING.to_string(),
        subtitle: PICK_ONE.to_string(),
        rows: Vec::new(),
    }
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
