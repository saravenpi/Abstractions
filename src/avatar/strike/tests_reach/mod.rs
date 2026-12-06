//! The reach matrix: every hand weapon of the catalogue against grown animals of 0.4, 5, 60 and
//! 600 kg standing 0.5, 1, 1.5 and 2 m ahead on flat ground, every gun, the bow and the javelin at
//! 2, 10, 30 and 40 m, the crosshair on the middle of the animal, in first and in third person.
//! Every blow the crosshair says is in reach lands; the guns and the javelin are in reach at every
//! gap, and every weapon lands on the two small animals at its nearest gap.

mod melee;
mod plans;
mod ranged;
mod stage;

use bevy::prelude::*;

use super::held::Held;
use super::moves::Family;
use super::stage::earth;
use crate::craft::arms::FORMS;
use crate::craft::build::Figure;
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;
use stage::{Animal, MASSES, View, animal, view};

/// The gaps the matrix places animals at for a melee blow, in metres: at the feet, close, a step
/// away and at arm's length with a long tool.
const NEAR: [f32; 4] = [0.5, 1.0, 1.5, 2.0];

/// The gaps the matrix places animals at for a gun, the bow and the javelin, in metres.
const FAR: [f32; 4] = [2.0, 10.0, 30.0, 40.0];

/// What a cell of the matrix came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    /// The crosshair said in reach and the blow landed.
    Hit,
    /// The crosshair said in reach and the blow missed: a failure.
    Miss,
    /// The crosshair said out of reach and the blow missed.
    Out,
    /// The crosshair said out of reach and the blow landed anyway.
    Past,
}

impl Cell {
    /// Returns the cell of a blow that `landed`, the crosshair saying `reach`.
    fn of(landed: bool, reach: bool) -> Self {
        match (landed, reach) {
            (true, true) => Cell::Hit,
            (false, true) => Cell::Miss,
            (false, false) => Cell::Out,
            (true, false) => Cell::Past,
        }
    }

    /// Returns the mark the matrix prints for this cell.
    fn mark(self) -> char {
        match self {
            Cell::Hit => 'H',
            Cell::Miss => '.',
            Cell::Out => '-',
            Cell::Past => '+',
        }
    }
}

/// Returns the weapon of `figure` from the catalogue, its head of flint, held at Earth.
fn made(figure: Figure) -> Held {
    let form = FORMS.iter().find(|f| f.figure == figure).expect("listed");
    let (recipe, materials) = form.made(Mineral::Flint);
    let build = recipe
        .design
        .build(&materials)
        .expect("every material is listed");
    Held::new(recipe, build, earth())
}

/// One row of the matrix: what it fires or swings, the view, and each cell.
type Row = (String, Vec<Cell>);

/// Returns the cells of a row: for each mass then each gap of `gaps`, what `blow` comes to with the
/// crosshair of `view` on the animal.
fn cells(gaps: [f32; 4], blow: impl Fn((Vec3, Vec3), &Animal) -> Cell, seen: View) -> Vec<Cell> {
    MASSES
        .iter()
        .flat_map(|mass| gaps.map(|gap| animal(*mass, gap)))
        .map(|beast| blow(view(seen, beast.centre()), &beast))
        .collect()
}

/// Returns every row of the matrix: each hand weapon of the catalogue but the javelin swung, then
/// each gun and the bow, and the javelin.
fn matrix() -> Vec<Row> {
    let mut rows = Vec::new();
    for seen in [View::Third, View::First] {
        for figure in Figure::ALL.into_iter().filter(|f| *f != Figure::Javelin) {
            let held = made(figure);
            let blow = |v, beast: &Animal| {
                let (point, reach) = melee::aim(&held, v, beast);
                Cell::of(melee::swung(&held, point, beast), reach)
            };
            let family = Family::of_shape(&held);
            let name = format!("{figure:?} ({family:?}) {seen:?}");
            rows.push((name, cells(NEAR, blow, seen)));
        }
        for kind in KINDS {
            let gun =
                |v, beast: &Animal| Cell::of(ranged::shot(kind, v, muzzle(seen, v), beast), true);
            rows.push((format!("{kind:?} {seen:?}"), cells(FAR, gun, seen)));
        }
        let javelin = made(Figure::Javelin);
        let throw = |v, beast: &Animal| {
            let reach = beast.centre().length() <= javelin.throw.range;
            Cell::of(ranged::thrown(&javelin, v, beast), reach)
        };
        rows.push((format!("javelin {seen:?}"), cells(FAR, throw, seen)));
    }
    rows
}

/// Returns where the muzzle of a gun is in `view` looking from `eye` along `dir`: at the hands
/// raised to the shoulder in third person, before the eyes in first.
fn muzzle(view: View, (eye, dir): (Vec3, Vec3)) -> Vec3 {
    match view {
        View::Third => Vec3::new(0.2, 0.3, -0.6),
        View::First => eye + dir * 0.65,
    }
}

/// With the crosshair on an animal of any size within the reach of the tool, every melee blow, every
/// round and every javelin lands on it, in first and in third person, and every weapon lands on an
/// animal of 0.4 and of 5 kg at its nearest gap.
#[test]
fn every_blow_within_reach_lands() {
    let rows = matrix();
    let mut missed = Vec::new();
    for (name, hits) in &rows {
        let marks: Vec<String> = hits
            .chunks(4)
            .map(|four| four.iter().map(|c| c.mark()).collect())
            .collect();
        println!("{name:<34} {}", marks.join(" "));
        let short = hits
            .chunks(4)
            .take(2)
            .any(|four| !matches!(four[0], Cell::Hit | Cell::Past));
        if short || hits.contains(&Cell::Miss) {
            missed.push(name.clone());
        }
    }
    assert!(missed.is_empty(), "missed within reach: {missed:?}");
}
