//! The rows of the shelf of the Craft tab and of the Recipes guide: each recipe of the open
//! category with its picture, its name and where it stands, in the column of the shelf that
//! scrolls. A row of the guide also says where the recipe is made.

use bevy::prelude::*;

use super::bench::{Bench, Listing};
use super::catalog_ui::{filtered_recipes, output_preview, standing};
use super::click::Press;
use super::render3d::preview_badge;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::build::station::Station;
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::ui::{Icon, Reveal, Role, Selected, Tone, empty_state, frame, icon_sized, text, theme};

/// Returns the name a recipe row shows: the name of `bp`, with how many it makes when more
/// than one.
fn row_name(bp: &Blueprint) -> String {
    match bp.output {
        BlueprintOutput::Stack { count, .. } | BlueprintOutput::ChosenBullet(count)
            if count > 1 =>
        {
            format!("{}, makes {count}", bp.name)
        }
        _ => bp.name.to_string(),
    }
}

/// Returns the words of a recipe row: its name over where it stands, each wrapping inside the
/// shelf.
fn row_words(bp: &Blueprint, stands: (Icon, Tone, String)) -> impl Bundle {
    let (mark, tone, words) = stands;
    let column = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let state = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S1),
        ..default()
    };
    let said = children![
        icon_sized(mark, tone, Role::Small.size()),
        text(words, Role::Small, tone)
    ];
    let name = text(row_name(bp), Role::Body, Tone::Plain);
    (column, children![name, (state, said)])
}

/// Returns one recipe row of the shelf: its picture beside its words, chosen when `selected`. A
/// row of the `guide` names where the recipe is made.
fn recipe_row(
    list_idx: usize,
    bp: &Blueprint,
    (pack, chosen, selected, guide): (&Pack, Mineral, bool, bool),
) -> impl Bundle {
    let row = Node {
        width: percent(100),
        padding: UiRect::all(px(theme::S2)),
        column_gap: px(theme::S2),
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let stands = standing(bp, (pack, chosen));
    let stands = match guide {
        true => super::guide::placed(bp, stands),
        false => stands,
    };
    let words = row_words(bp, stands);
    let picture = preview_badge(output_preview(bp, made_of(bp, pack, chosen)), 36.0, false);
    (
        Press::Recipe(list_idx),
        frame(),
        Selected(selected),
        row,
        children![picture, words],
    )
}

/// Returns the line at the end of the list that says how many recipes the book of `pack` has
/// still to learn and how, or nothing once it knows them all.
pub fn to_learn(pack: &Pack) -> Option<String> {
    let left = pack.book.to_learn();
    let noun = ["recipes", "recipe"][usize::from(left == 1)];
    let how = "Carry a new material to learn what it makes.";
    (left > 0).then(|| format!("{left} more {noun} to learn. {how}"))
}

/// Returns the title of the empty state of `listing`: what is not there, and where.
pub fn nothing_words(listing: Listing) -> &'static str {
    match listing {
        Listing::Here(None) => "Nothing to make by hand with what you carry",
        Listing::Here(Some(_)) => "Nothing to make here with what you carry",
        Listing::Guide => "No recipe of this kind learnt yet",
    }
}

/// Spawns why `listing` shows nothing under `parent`, and how to gather.
fn nothing(parent: &mut ChildSpawnerCommands, listing: Listing) {
    let why = match listing {
        Listing::Guide => "Carry a new material to learn what it makes.",
        Listing::Here(_) => {
            "Break rocks, chop trees or dig the ground. Recipes lists what you know."
        }
    };
    parent.spawn(empty_state(Icon::Pack, nothing_words(listing), why));
    parent.spawn(super::legend::gather());
}

/// Spawns the rows of the recipe list of the open tab under `parent`, the scrolling column of
/// the shelf: on Craft what can be made with `station` in reach, on the guide every known recipe
/// with where it is made. The chosen row is brought into view, so the arrows never leave it out
/// of sight.
pub fn recipe_list(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (bench, station): (&Bench, Option<Station>),
) {
    let listing = bench.listing(station);
    let recipes = filtered_recipes(listing, bench.category, pack, bench.bullet_mineral);
    if recipes.is_empty() {
        return nothing(parent, listing);
    }
    let active = bench.recipe_idx.min(recipes.len() - 1);
    let guide = listing == Listing::Guide;
    let col = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S1),
        ..default()
    };
    parent.spawn(col).with_children(|list| {
        for (i, bp) in recipes.iter().enumerate() {
            let shown = (pack, bench.bullet_mineral, i == active, guide);
            let mut row = list.spawn(recipe_row(i, bp, shown));
            if i == active {
                row.insert(Reveal);
            }
        }
    });
    parent.spawn(text(
        to_learn(pack).unwrap_or_default(),
        Role::Small,
        theme::TEXT_2,
    ));
}
