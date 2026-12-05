//! Tests of the cards of every kind of place: each measure writes its unit and each row has
//! its picture. The cards are shared with the width tests of the detail panel of the map,
//! `crate::map::screen::detail`, which replace the width tests of the old side panel.

use super::detail::{Card, Row, card};
use super::groups::SKY;
use super::tests_detail::{records, world};
use super::{Atlas, View};
use crate::universe::{BodyId, PlanetClass, PlanetSpec, Rings, Universe};

/// Returns the card of `planet` on `line`, with its line on life at the end of its last group
/// as the panel shows it.
fn alive(line: &super::Line, planet: &PlanetSpec, universe: &Universe) -> Card {
    let mut shown = card(line, Some(planet), universe);
    let life = [
        super::odds::row(universe, planet, line.visited),
        super::odds::meaning(universe, planet, line.visited),
    ];
    let more = shown
        .rows
        .iter()
        .position(|row| matches!(row, Row::Heading(_, name) if *name == SKY));
    let at = more.unwrap_or(shown.rows.len());
    shown.rows.splice(at..at, life);
    shown
}

/// Returns the cards of every class, of a gas giant with the most moons and wide rings, of a
/// moon and of a planet not charted, each charted one led by its line on life.
pub fn planets(universe: &Universe) -> Vec<Card> {
    let classes = records().map(|record| {
        let (line, planet) = world(record);
        alive(&line, &planet, universe)
    });
    let (line, planet) = world(records()[0]);
    let mut giant = PlanetSpec {
        moons: 6,
        rings: Some(Rings {
            inner: 9.9e8,
            outer: 9.9e9,
            density: 0.5,
            color: Default::default(),
        }),
        ..planet.clone()
    };
    giant.record.class = PlanetClass::GasGiant;
    let moon = PlanetSpec {
        id: BodyId {
            moon: 1,
            ..planet.id
        },
        ..planet
    };
    let others = [&giant, &moon].map(|body| alive(&line, body, universe));
    let uncharted = card(&line, None, universe);
    classes
        .into_iter()
        .chain(others)
        .chain([uncharted])
        .collect()
}

/// Returns the cards of the home star and of every known galaxy.
pub fn far(universe: &Universe) -> Vec<Card> {
    let atlas = Atlas::new(universe);
    let view = View {
        universe,
        atlas: &atlas,
        ship: Default::default(),
        time: 0.0,
    };
    let star = view.system(universe.home().star).into_iter().take(1);
    let lines = star.chain(view.universe());
    lines.map(|line| card(&line, None, universe)).collect()
}

/// Every measure of every planet card writes its unit: kilometres, multiples of home, degrees Celsius, and
/// minutes, hours or days for time.
#[test]
fn every_measure_writes_its_unit() {
    let universe = Universe::new(7);
    let units = [
        ("Radius", " km"),
        ("Gravity", " x home"),
        ("Air", " x home"),
        ("Deck air", " x home"),
        ("Temperature", " C"),
    ];
    for shown in planets(&universe) {
        for row in &shown.rows {
            let Row::Stat { label, value, .. } = row else {
                continue;
            };
            if let Some((_, unit)) = units.iter().find(|(name, _)| name == label) {
                assert!(value.ends_with(unit), "{label}: {value}");
            }
            if matches!(*label, "Day" | "Year" | "Orbit") {
                assert!(
                    value.ends_with("min") || value.ends_with("days"),
                    "{label}: {value}"
                );
            }
        }
    }
}

/// Every row of every card says what it is with a picture: a heading and a stat carry an icon
/// that has a glyph, and only sentences, which explain the row above them, go without. The
/// cards of a star and of a galaxy have no bare row.
#[test]
fn every_row_of_every_card_has_an_icon() {
    let universe = Universe::new(7);
    let cards: Vec<Card> = planets(&universe)
        .into_iter()
        .chain(far(&universe))
        .collect();
    assert!(cards.len() > 8);
    let mut seen = 0;
    for shown in &cards {
        for row in &shown.rows {
            let icon = match row {
                Row::Heading(icon, _) | Row::Stat { icon, .. } => *icon,
                Row::Note(_) | Row::Meaning(_) => continue,
            };
            assert!(crate::ui::Icon::ALL.contains(&icon), "{row:?}");
            seen += 1;
        }
    }
    assert!(seen > 60, "{seen} rows with an icon");
    for shown in far(&universe) {
        let bare = shown
            .rows
            .iter()
            .filter(|row| !matches!(row, Row::Heading(..) | Row::Stat { .. } | Row::Note(_)));
        assert_eq!(bare.count(), 0, "{shown:?}");
        assert!(shown.rows.iter().any(|row| matches!(row, Row::Stat { .. })));
    }
}
