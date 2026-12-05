//! What the chosen recipe gives, in the recipe panel: the bars of the hand weapon or pickaxe it
//! makes, as the pack draws them for a made one, and the defense of an armour piece, read for the
//! ore chosen. Taking the next ore changes them, so the choice has an outcome the player sees. Under
//! the bars of an edged weapon stands the life of its edge in blows: a hard stone cuts everything
//! and dulls soon, a tough metal lasts and glances off what is harder than it.

use bevy::prelude::*;

use super::grid_detail::BAR_LABEL;
use super::sheet::{Gauge, armor_gauges, blows, gauges, sheet};
use crate::craft::armor::Armor;
use crate::craft::arms::form_of;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, IngredientNeed};
use crate::craft::build::{Figure, Place};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::called;
use crate::ui::units::fixed;
use crate::ui::{Role, Tone, label, stat_in};

/// Returns true when `bp` takes an ore the player chooses.
pub fn takes_ore(bp: &Blueprint) -> bool {
    let chosen = |need: &IngredientNeed| {
        matches!(
            need,
            IngredientNeed::ChosenMineral | IngredientNeed::AnyMineral { .. }
        )
    };
    bp.inputs.iter().any(|input| chosen(&input.need))
}

/// Returns the bars of the catalogue weapon of `figure` with a head of `head`, used at `place`:
/// reach, mass, what its head does and its swing. None for a figure the catalogue does not make.
fn weapon(figure: Figure, head: Mineral, place: &Place) -> Vec<Gauge> {
    let made = form_of(figure).and_then(|form| Some((form.build(head)?, form.intent)));
    made.map_or_else(Vec::new, |(build, intent)| {
        gauges(&sheet(&build, intent, place), intent).to_vec()
    })
}

/// Returns the bars of what `bp` makes of the mineral `made` at `place`: those of a hand weapon or
/// a pickaxe, the defense and the shield of an armour piece, and none for anything else.
pub fn result_gauges(bp: &Blueprint, made: Mineral, place: &Place) -> Vec<Gauge> {
    match bp.output {
        BlueprintOutput::Melee(figure) => weapon(figure, made, place),
        BlueprintOutput::Armor { slot, shielded } => armor_gauges(&Armor {
            id: 0,
            slot,
            mineral: made,
            shielded,
            wear: 0.0,
        }),
        _ => Vec::new(),
    }
}

/// Returns the line that says how many blows the edge of the hand weapon `bp` makes of `made` lasts
/// at `place` before it is dull. Nothing for a blunt weapon, which never dulls, for a pickaxe,
/// which digging does not wear, and for what is no weapon.
pub fn edge_line(bp: &Blueprint, made: Mineral, place: &Place) -> Option<String> {
    let BlueprintOutput::Melee(figure) = bp.output else {
        return None;
    };
    let form = form_of(figure).filter(|_| figure != Figure::Pickaxe)?;
    let life = sheet(&form.build(made)?, form.intent, place).life?;
    Some(format!("Edge life: {} blows", fixed(blows(life), 0)))
}

/// Spawns under `col` what `bp` gives when made of `made` at `place`: a heading that names the
/// ore when the recipe takes one, then one bar a line, then the life of the edge of an edged
/// weapon. Nothing for a recipe with no bars.
pub fn result(col: &mut ChildSpawnerCommands, bp: &Blueprint, made: Mineral, place: &Place) {
    let bars = result_gauges(bp, made, place);
    if bars.is_empty() {
        return;
    }
    let heading = match takes_ore(bp) {
        true => format!("Result with {}", called(&Stuff::Mineral(made))),
        false => "Result".to_string(),
    };
    col.spawn(label(heading, Role::Small, Tone::Muted));
    for bar in bars {
        col.spawn(stat_in(BAR_LABEL, bar.label, bar.share, bar.value));
    }
    if let Some(line) = edge_line(bp, made, place) {
        col.spawn(label(line, Role::Small, Tone::Muted));
    }
}
