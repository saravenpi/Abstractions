//! Computer tests: the stones of the card of a planet, the ones home lacks first, the short row
//! on the card and the whole list behind More.

use super::detail::{Row, card, visible};
use super::stones::{LABEL, LIST_CHARS, NEW, VALUE_CHARS, full, row, short, sorted};
use super::tests_card::fact;
use super::tests_detail::{records, world};
use crate::craft::pack::mineral_name;
use crate::universe::{PlanetClass, PlanetRecord, Universe};
use crate::world::rocks::Mineral;

/// Returns the value of the short row of `record` against `home`.
fn value(record: &PlanetRecord, home: &PlanetRecord) -> String {
    match row(record, home) {
        Some(Row::Stat { value, .. }) => value,
        other => panic!("no row of stones: {other:?}"),
    }
}

/// A list of stones is cut to the room it has, names the first stone whatever the room, and
/// counts what it leaves out.
#[test]
fn a_list_of_stones_is_cut_to_its_room() {
    let stones = [Mineral::Copper, Mineral::Galena, Mineral::Pyrite];
    assert_eq!(short(&stones, 100), "copper, galena, pyrite");
    assert_eq!(short(&stones, 17), "copper, galena +1");
    assert_eq!(short(&stones, 16), "copper +2");
    assert_eq!(short(&stones, 0), "copper +2");
    assert_eq!(short(&[], 10), "");
}

/// An ice world seen from an island home names cryolite as a stone home lacks and keeps copper,
/// which lies under both, for the rest of the list. The short row fits its line.
#[test]
fn the_stones_home_lacks_come_first() {
    let [_, island, _, ice, ..] = records();
    let (new, same) = sorted(&ice, &island);
    assert!(new.contains(&Mineral::Cryolite), "{new:?}");
    assert!(same.contains(&Mineral::Copper) && !new.contains(&Mineral::Copper));
    let said = value(&ice, &island);
    assert!(said.starts_with(NEW), "{said}");
    assert!(said.chars().count() <= VALUE_CHARS, "{said}");
    let rows = full(&ice, &island);
    assert_eq!(rows[0], Row::Heading(crate::ui::Icon::Terrain, LABEL));
    let lines: Vec<&str> = rows[1..]
        .iter()
        .map(|row| match row {
            Row::Meaning(words) => words.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert!(lines[0].starts_with("Not at home: "), "{lines:?}");
    assert!(lines.iter().all(|line| line.chars().count() <= LIST_CHARS));
    let whole = lines.join(", ");
    for stone in new.iter().chain(&same) {
        assert!(whole.contains(mineral_name(*stone)), "{stone:?}: {whole}");
    }
    assert!(whole.contains("At home too: "), "{whole}");
}

/// A world seen from itself has no new stone: the short row lists what it holds, and the whole
/// list says they are found here. A gas giant has no ground and says nothing of stones.
#[test]
fn a_world_with_nothing_new_lists_what_it_holds() {
    let island = records()[1];
    let said = value(&island, &island);
    assert!(
        !said.starts_with(NEW) && said.starts_with("basalt"),
        "{said}"
    );
    assert!(said.chars().count() <= VALUE_CHARS, "{said}");
    let rows = full(&island, &island);
    assert!(matches!(&rows[1], Row::Meaning(words) if words.starts_with("Found here: ")));
    let giant = PlanetRecord {
        class: PlanetClass::GasGiant,
        ..island
    };
    assert_eq!(row(&giant, &island), None);
    assert!(full(&giant, &island).is_empty());
}

/// The card of a charted planet shows the short row before More and the whole list behind it.
/// A planet not charted says nothing of its stones, like its class and its air.
#[test]
fn the_card_shows_stones_only_for_a_charted_planet() {
    let universe = Universe::new(7);
    let (line, planet) = world(records()[3]);
    let known = card(&line, Some(&planet), &universe);
    let folded = visible(&known.rows, false);
    let short = |row: &Row| matches!(row, Row::Stat { label, .. } if *label == LABEL);
    assert!(folded.iter().any(short), "{folded:?}");
    let heading = |row: &Row| matches!(row, Row::Heading(_, name) if *name == LABEL);
    assert!(!folded.iter().any(heading));
    assert!(known.rows.iter().any(heading));
    let hidden = card(&line, None, &universe);
    assert_eq!(fact(&hidden, LABEL), None);
    assert!(!hidden.rows.iter().any(heading));
}
