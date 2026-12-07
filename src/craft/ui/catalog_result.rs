//! What the chosen recipe makes, at the top of the detail panel: the bars of the hand weapon or pickaxe it
//! makes, as the pack draws them for a made one, and the defense of an armour piece, read for the
//! ore chosen. Taking the next ore changes them, so the choice has an outcome the player sees. Under
//! the bars of an edged weapon stands the life of its edge in blows: a hard stone cuts everything
//! and dulls soon, a tough metal lasts and glances off what is harder than it. A fitting of the
//! ship shows its mass, the power it draws and the heat it makes or sheds.

use bevy::prelude::*;

use super::bench::Bench;
use super::catalog_panel::chosen;
use super::fit_sheet::fit_gauges;
use super::grid_detail::BAR_LABEL;
use super::sheet::{Gauge, armor_gauges, blows, gauges, sheet};
use crate::craft::armor::Armor;
use crate::craft::arms::form_of;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, IngredientNeed};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::build::station::Station;
use crate::craft::build::{Figure, Place};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::{Pack, called};
use crate::ui::units::fixed;
use crate::ui::{Line, Role, Tone, caps, label, stat_in, text, theme};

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
/// a pickaxe, the defense and the shield of an armour piece, the budgets of a fitting, and none
/// for anything else.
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
        BlueprintOutput::Stack {
            stuff: Stuff::Fitting(fitting),
            ..
        } => fit_gauges(fitting),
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

/// Returns the heading over what `bp` makes of `made`: "Result", with the ore when the recipe
/// takes one, as "Result in basalt".
pub fn makes_heading(bp: &Blueprint, made: Mineral) -> String {
    match takes_ore(bp) {
        true => format!("Result in {}", called(&Stuff::Mineral(made)).to_lowercase()),
        false => "Result".to_string(),
    }
}

/// Spawns under `col` what `bp` makes of `made` at `place`: a heading that names the ore when
/// the recipe takes one, then one bar a line, then the life of the edge of an edged weapon.
/// Nothing for a recipe with no bars.
fn result(col: &mut ChildSpawnerCommands, bp: &Blueprint, made: Mineral, place: &Place) {
    let bars = result_gauges(bp, made, place);
    if bars.is_empty() {
        return;
    }
    let heading = caps(&makes_heading(bp, made));
    col.spawn((Node::default(), Line(Role::Small), children![heading]));
    for bar in bars {
        col.spawn(stat_in(BAR_LABEL, bar.label, bar.share, bar.value));
    }
    if let Some(line) = edge_line(bp, made, place) {
        col.spawn(label(line, Role::Small, Tone::Muted));
    }
}

/// Spawns at the top of the detail panel what the chosen recipe makes at `place`, made of the
/// ore it takes from the pack, or that there is nothing to make while the list is empty.
pub fn recipe_makes(
    parent: &mut ChildSpawnerCommands,
    (pack, bench, station): (&Pack, &Bench, Option<Station>),
    place: &Place,
) {
    let Some(bp) = chosen(pack, bench, station) else {
        let why = "Nothing to make in this category yet.";
        parent.spawn(text(why, Role::Small, theme::TEXT_2));
        return;
    };
    result(parent, bp, made_of(bp, pack, bench.bullet_mineral), place);
}
