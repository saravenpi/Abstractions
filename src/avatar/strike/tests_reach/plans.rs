//! The reach matrix over every body plan: the hurtboxes of every plan and archetype, at 0.4, 5, 60
//! and 600 kg, take the blows the crosshair says reach them, as the grazer's do.

use bevy::prelude::*;

use super::stage::{MASSES, View, grown, placed, view};
use super::{Cell, made, melee};
use crate::craft::build::Figure;
use crate::life::Plan;
use crate::life::body::archetypes;

/// Every animal plan but the swarm, whose members are drawn apart from its body.
const PLANS: [Plan; 5] = [
    Plan::Skeletal,
    Plan::Segmented,
    Plan::Radial,
    Plan::Amorphous,
    Plan::Crystalline,
];

/// The shortest, a blunt and the longest hand weapon.
const TOOLS: [Figure; 3] = [Figure::Knife, Figure::Hammer, Figure::Spear];

/// The gaps of the check, in metres: at the feet and close.
const GAPS: [f32; 2] = [0.5, 1.0];

/// Returns the cell of a light blow of `figure` at the animal of `form` and `mass` kilograms `gap`
/// metres ahead, the crosshair of the third person on its middle.
fn cell(figure: Figure, (form, mass): ((Plan, u8), f32), gap: f32) -> Cell {
    let held = made(figure);
    let beast = placed(&grown(form, mass), gap);
    let (point, reach) = melee::aim(&held, view(View::Third, beast.centre()), &beast);
    Cell::of(melee::swung(&held, point, &beast), reach)
}

/// Returns every plan and archetype with each mass and its index among [`MASSES`].
fn forms() -> Vec<((Plan, u8), usize, f32)> {
    PLANS
        .into_iter()
        .flat_map(|plan| (0..archetypes(plan)).map(move |a| (plan, a)))
        .flat_map(|form| {
            MASSES
                .into_iter()
                .enumerate()
                .map(move |(m, mass)| (form, m, mass))
        })
        .collect()
}

/// Returns what is wrong with the blows of `figure` at the animal of `form` and `mass` kilograms,
/// the `m`th mass: a blow in reach that missed, or a small animal not struck at the nearest gap.
fn fault((form, m, mass): ((Plan, u8), usize, f32), figure: Figure) -> Option<String> {
    let cells = GAPS.map(|gap| cell(figure, (form, mass), gap));
    let short = m < 2 && !matches!(cells[0], Cell::Hit | Cell::Past);
    (short || cells.contains(&Cell::Miss))
        .then(|| format!("{form:?} {mass} kg {figure:?} {cells:?}"))
}

/// With the crosshair on an animal of any plan, archetype and size, the knife, the hammer and the
/// spear land every blow the crosshair says is in reach, and land at the nearest gap on the animals
/// of 0.4 and 5 kg.
#[test]
fn every_plan_takes_the_blows_in_reach() {
    let missed: Vec<String> = forms()
        .into_iter()
        .flat_map(|f| TOOLS.into_iter().filter_map(move |figure| fault(f, figure)))
        .collect();
    assert!(missed.is_empty(), "missed within reach: {missed:#?}");
}
