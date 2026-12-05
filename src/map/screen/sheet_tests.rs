//! Tests of what the detail panel says: every row of a record shows at each level of what is
//! known, and a value not known says how to learn it.

use super::{UNKNOWN, alive, mark, place, veiled};
use crate::computer::{Line, Row, Target, record};
use crate::map::here::Here;
use crate::ui::Icon;
use crate::universe::Universe;

/// Returns one measure called `label` that reads `value`.
fn stat(label: &'static str, value: &str) -> Row {
    Row::Stat {
        icon: Icon::Info,
        label,
        value: value.to_string(),
        note: String::new(),
    }
}

/// Returns the labels of the measures of `rows`, in order.
fn labels(rows: &[Row]) -> Vec<&'static str> {
    let label = |row: &Row| match row {
        Row::Stat { label, .. } => Some(*label),
        _ => None,
    };
    rows.iter().filter_map(label).collect()
}

/// Returns the row of the home planet, as a chart of its system lists it.
fn home_line(universe: &Universe) -> Line {
    let body = universe.planet(universe.home());
    Line {
        title: body.name.clone(),
        detail: String::new(),
        target: Target::Body(body.id),
        distance: 0.0,
        visited: false,
        at: Default::default(),
    }
}

/// A world not visited keeps every row of its record, a row added later included: the values
/// the computer has stay, each other one says to visit, and the advice comes last.
#[test]
fn an_unknown_world_keeps_every_row() {
    let full = vec![
        Row::Heading(Icon::Planet, "Size"),
        stat("Radius", "6 000 km"),
        Row::Meaning("Firm ground".to_string()),
        Row::Heading(Icon::Info, "Ground"),
        stat("Stones", "Basalt"),
    ];
    let known = [stat("Radius", "6 000 km"), Row::Note("Fly there.")];
    let rows = veiled(full, &known);
    assert_eq!(labels(&rows), ["Radius", "Stones"]);
    assert_eq!(rows[1], stat("Radius", "6 000 km"));
    assert_eq!(rows[3], stat("Stones", UNKNOWN));
    assert_eq!(rows.last(), Some(&Row::Note("Fly there.")));
}

/// The line on life leads the card, with what it means after its value on the same row.
#[test]
fn the_line_on_life_leads_the_card() {
    let life = [
        stat("Life", "Plants"),
        Row::Meaning("Something grows".to_string()),
    ];
    let rows = vec![stat("Gravity", "9.8 m/s2"), stat("Tilt", "3 deg")];
    let shown = alive(rows, life);
    assert_eq!(labels(&shown), ["Life", "Gravity", "Tilt"]);
    let said = Row::Stat {
        icon: Icon::Info,
        label: "Life",
        value: "Plants".to_string(),
        note: "Something grows".to_string(),
    };
    assert_eq!(shown[0], said);
}

/// The panel of a real planet lists exactly the measures of its record, known or not, and a
/// known one hides no value.
#[test]
fn the_panel_follows_the_record() {
    let universe = Universe::new(5);
    let line = home_line(&universe);
    let body = universe.planet(universe.home());
    let whole = labels(&record(&body, &body));
    let known = place(&line, (Some(&body), None), &universe);
    let veiled = place(&line, (None, None), &universe);
    assert_eq!(labels(&known.rows), whole);
    assert_eq!(labels(&veiled.rows), whole);
    let hidden = |row: &&Row| matches!(row, Row::Stat { value, .. } if value == UNKNOWN);
    assert_eq!(known.rows.iter().filter(hidden).count(), 0);
    assert!(veiled.rows.iter().filter(hidden).count() > 0);
    assert_eq!(known.title, body.name);
}

/// A mark is named by what it is and says where it is.
#[test]
fn a_mark_says_where_it_is() {
    let card = mark(Here::Ship, "340 m".to_string());
    assert_eq!(
        (card.title.as_str(), card.subtitle.as_str()),
        ("Ship", "340 m")
    );
    assert!(card.rows.is_empty());
}
