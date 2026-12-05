//! The rows of the shelf of the Craft tab and of the Recipes guide: each recipe of the open
//! category on one line, with its picture, its name, a short fact and the dot of what the pack can
//! make now, in the column of the shelf that scrolls. The centre says where the recipe stands in
//! full.

use bevy::prelude::*;

use super::bench::{Bench, Listing};
use super::catalog_ui::{filtered_recipes, output_preview};
use super::click::Press;
use super::render3d::preview_badge;
use super::stock_rows::room;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput};
use crate::craft::build::catalog_craft::max_craftable;
use crate::craft::build::catalog_ore::made_of;
use crate::craft::build::learn::{Shelf, shelf};
use crate::craft::build::station::Station;
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::ui::{Icon, PickRow, Reveal, Role, clipped, empty_state, pick_row, text, theme};

/// Returns the name the centre shows over the chosen recipe: the name of `bp`, with how many it
/// makes when more than one. A row of the list shows the bare name, which fits its one line.
pub(super) fn row_name(bp: &Blueprint) -> String {
    match bp.output {
        BlueprintOutput::Stack { count, .. } | BlueprintOutput::ChosenBullet(count)
            if count > 1 =>
        {
            format!("{}, makes {count}", bp.name)
        }
        _ => bp.name.to_string(),
    }
}

/// Returns the short fact at the end of the row of `bp`: how many the pack makes of it with the
/// `chosen` mineral, "Goal" for a recipe still to learn, or "Short" when the pack lacks a part.
pub fn row_fact(bp: &Blueprint, (pack, chosen): (&Pack, Mineral)) -> String {
    if shelf(&pack.book, bp) == Shelf::Goal {
        return "Goal".to_string();
    }
    match max_craftable(bp, pack, chosen) {
        0 => "Short".to_string(),
        most => format!("{most}"),
    }
}

/// Spawns one recipe row of the shelf under `list`: its picture, its name, its fact and the dot
/// when the pack makes it now. The `selected` row is on the selection fill and kept in view.
fn recipe_row(
    list: &mut ChildSpawnerCommands,
    (list_idx, bp): (usize, &Blueprint),
    (pack, chosen, selected): (&Pack, Mineral, bool),
) {
    let fact = row_fact(bp, (pack, chosen));
    let face = PickRow {
        title: clipped(bp.name, room(&fact)),
        dot: max_craftable(bp, pack, chosen) > 0,
        fact,
        selected,
    };
    let picture = preview_badge(
        output_preview(bp, made_of(bp, pack, chosen)),
        theme::ICON,
        false,
    );
    let mut row = list.spawn((Press::Recipe(list_idx), pick_row(picture, &face)));
    if selected {
        row.insert(Reveal);
    }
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
    let col = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S1),
        margin: UiRect::bottom(px(theme::S2)),
        ..default()
    };
    parent.spawn(col).with_children(|list| {
        for (i, bp) in recipes.iter().enumerate() {
            recipe_row(list, (i, bp), (pack, bench.bullet_mineral, i == active));
        }
    });
    parent.spawn(text(
        to_learn(pack).unwrap_or_default(),
        Role::Small,
        theme::TEXT_2,
    ));
}
