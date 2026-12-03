//! Categorized Crafting Workshop category strip and affordability-filtered recipe cards.

use bevy::prelude::*;

use super::bench::Bench;
use super::click::Press;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::arms::form_of;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, Category, catalog};
use crate::craft::build::catalog_craft::{ingredient_have, ingredient_sample, max_craftable};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::build::station::{Station, refused};
use crate::craft::build::{Figure, Look};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::Pack;
use crate::ui::{Icon, Role, Selected, Tone, empty_state, frame, icon_sized, label, theme};

/// Returns blueprints belonging to `category`, checked against `pack` with `chosen` mineral.
pub fn filtered_recipes(
    category: Category,
    pack: &Pack,
    chosen: Mineral,
) -> Vec<&'static Blueprint> {
    catalog()
        .iter()
        .filter(|bp| match category {
            Category::All => true,
            Category::Craftable => max_craftable(bp, pack, chosen) > 0,
            Category::Tools => false,
            other => bp.category == other,
        })
        .collect()
}

/// Resolves the canonical 3D preview of `bp`'s produced item, made of `chosen`: pass the mineral
/// [`made_of`] names, so the preview shows the item the craft makes.
pub fn output_preview(bp: &Blueprint, chosen: Mineral) -> ItemPreview {
    match bp.output {
        BlueprintOutput::Stack { stuff, .. } => ItemPreview::from_stuff(&stuff),
        BlueprintOutput::ChosenBullet(_) => ItemPreview::Bullet(chosen),
        BlueprintOutput::Firearm(kind) => ItemPreview::Gun(kind, chosen),
        BlueprintOutput::Melee(figure) => melee(figure, chosen),
        BlueprintOutput::Armor { slot, shielded } => ItemPreview::Armor {
            slot,
            mineral: chosen,
            shielded,
        },
    }
}

/// Returns the preview of a hand weapon of `figure` with a head of `chosen`, or the bare mineral
/// when the catalogue has no such weapon.
fn melee(figure: Figure, chosen: Mineral) -> ItemPreview {
    let Some(form) = form_of(figure) else {
        return ItemPreview::Mineral(chosen);
    };
    let head = Stuff::Mineral(chosen);
    let shaft = Stuff::Wood(WoodKind::Stick);
    form.build(chosen)
        .map_or(ItemPreview::Mineral(chosen), |build| {
            ItemPreview::Tool(Look::of(&build, form.intent, Some(&head), Some(&shaft)))
        })
}

/// Spawns the six category tabs (`All`, `Craftable`, `Basics`, `Weapons`, `Base`, `Tools`).
pub fn categories(parent: &mut ChildSpawnerCommands, active: Category) {
    let bar = Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S1),
        margin: UiRect::bottom(px(theme::S3)),
        ..default()
    };
    parent.spawn(bar).with_children(|row| {
        for cat in Category::ALL {
            row.spawn((
                Press::Category(cat),
                frame(),
                Selected(cat == active),
                Node {
                    height: px(theme::ROW_HEIGHT),
                    padding: UiRect::horizontal(px(theme::INSET)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![label(
                    cat.label(),
                    Role::Small,
                    if cat == active {
                        Tone::Plain
                    } else {
                        Tone::Muted
                    }
                )],
            ));
        }
    });
}

/// Returns what the pack lacks to make `bp` once, as "Needs 2 flint, 1 stick": how many more of
/// each ingredient, by its name.
pub fn lacking(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> String {
    let short = bp.inputs.iter().filter_map(|input| {
        let have = ingredient_have(pack, &input.need, chosen);
        let lack = u32::from(input.count).saturating_sub(have);
        let (name, _) = ingredient_sample(&input.need, pack, chosen);
        (lack > 0).then(|| format!("{lack} {}", name.to_lowercase()))
    });
    format!("Needs {}", short.collect::<Vec<_>>().join(", "))
}

/// Returns where the recipe `bp` stands, as its row says it under its name: an icon, its tone
/// and the words. A recipe `locked` away from a station needs a workbench, one the pack covers
/// says how many it can make, and any other says what is missing. The icon and the words tell
/// the three apart, not a colour.
pub fn standing(
    bp: &Blueprint,
    (pack, chosen, locked): (&Pack, Mineral, bool),
) -> (Icon, Tone, String) {
    match (locked, max_craftable(bp, pack, chosen)) {
        (true, _) => (Icon::Workshop, Tone::Muted, "Needs a workbench".to_string()),
        (false, 0) => (Icon::Danger, Tone::Muted, lacking(bp, pack, chosen)),
        (false, most) => (Icon::Check, Tone::Plain, format!("Can make {most}")),
    }
}

/// Spawns one recipe row card in the left list of the Crafting Workshop.
fn recipe_row(
    list_idx: usize,
    bp: &Blueprint,
    (pack, chosen, selected, locked): (&Pack, Mineral, bool, bool),
) -> impl Bundle {
    let (mark, tone, words) = standing(bp, (pack, chosen, locked));
    let name = match bp.output {
        BlueprintOutput::Stack { count, .. } | BlueprintOutput::ChosenBullet(count)
            if count > 1 =>
        {
            format!("{}, makes {count}", bp.name)
        }
        _ => bp.name.to_string(),
    };
    let row = Node {
        width: percent(100),
        padding: UiRect::all(px(theme::S2)),
        column_gap: px(theme::S2),
        align_items: AlignItems::Center,
        ..default()
    };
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
        label(words, Role::Small, tone)
    ];
    let lines = children![label(name, Role::Body, Tone::Plain), (state, said)];
    let picture = preview_badge(output_preview(bp, made_of(bp, pack, chosen)), 36.0, false);
    (
        Press::Recipe(list_idx),
        frame(),
        Selected(selected),
        row,
        children![picture, (column, lines)],
    )
}

/// Spawns the scrollable recipe selector list on the left side of the Crafting Workshop. With no
/// `station` in reach, a recipe that is not made by hand says it needs a workbench.
pub fn recipe_list(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (bench, station): (&Bench, Option<Station>),
) {
    let recipes = filtered_recipes(bench.category, pack, bench.bullet_mineral);
    if recipes.is_empty() {
        parent.spawn(empty_state(
            Icon::Pack,
            "Nothing to make yet",
            "Break rocks, chop trees or dig the ground, or switch to All to see every recipe.",
        ));
        parent.spawn(super::legend::gather());
        return;
    }
    let active = bench.recipe_idx.min(recipes.len() - 1);
    let col = Node {
        width: px(theme::span(5)),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    parent.spawn(col).with_children(|list| {
        for (i, bp) in recipes.iter().enumerate() {
            let locked = refused(bp, station).is_some();
            let shown = (pack, bench.bullet_mineral, i == active, locked);
            list.spawn(recipe_row(i, bp, shown));
        }
    });
}
