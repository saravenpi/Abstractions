//! Right-hand Crafting Workshop recipe inspector: 3D preview, Have/Need checklist, hints, and the
//! buttons that make one, five or all of a recipe.

use bevy::prelude::*;

use super::bench::Bench;
use super::catalog_ui::{filtered_recipes, output_preview};
use super::click::Press;
use super::keys::{Bind, ORE_KEY, RECIPE_BINDS};
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::build::catalog::{Blueprint, IngredientNeed, missing_hint};
use crate::craft::build::catalog_craft::{ingredient_have, ingredient_sample, max_craftable};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::ui::{Icon, Role, Tip, Tone, action, frame, key_cap, label, notice_row, text, theme};

/// Spawns one Have/Need ingredient requirement row with its 3D thumbnail and gathering hint.
fn ingredient_row(
    parent: &mut ChildSpawnerCommands,
    need: IngredientNeed,
    req_count: u16,
    pack: &Pack,
    chosen: Mineral,
) {
    let have = ingredient_have(pack, &need, chosen);
    let ok = have >= u32::from(req_count);
    let (item_label, sample_stuff) = ingredient_sample(&need, pack, chosen);
    let status_color = if ok { theme::ACCENT } else { theme::TEXT_2 };
    let count_line = format!("{have} / {req_count}");
    let row_node = Node {
        width: percent(100),
        padding: UiRect::all(px(theme::S2)),
        column_gap: px(theme::S2),
        align_items: AlignItems::Center,
        ..default()
    };
    let right_col = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let preview = ItemPreview::from_stuff(&sample_stuff);
    parent
        .spawn((row_node, BackgroundColor(theme::SLOT_EMPTY)))
        .with_children(|r| {
            r.spawn(preview_badge(preview, 28.0, false));
            r.spawn(right_col).with_children(|c| {
                c.spawn((
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(theme::S2),
                        ..default()
                    },
                    children![
                        label(item_label, Role::Small, Tone::Plain),
                        text(count_line, Role::Small, status_color),
                    ],
                ));
                if !ok {
                    c.spawn((
                        text(missing_hint(&need, chosen), Role::Small, theme::TEXT_2),
                        TextLayout::default(),
                    ));
                }
            });
        });
}

/// Renders the recipe header, optional mineral cycler, and full Have/Need checklist on the right.
pub fn recipe_inspector(parent: &mut ChildSpawnerCommands, pack: &Pack, bench: &Bench) {
    let recipes = filtered_recipes(bench.category, pack, bench.bullet_mineral);
    let Some(bp) = recipes.get(bench.recipe_idx.min(recipes.len().saturating_sub(1))) else {
        return;
    };
    let chosen = bench.bullet_mineral;
    let inspector_node = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        padding: UiRect::all(px(theme::S3)),
        ..default()
    };
    parent
        .spawn((inspector_node, BackgroundColor(theme::PANEL)))
        .with_children(|col| {
            spawn_inspector_body(col, bp, pack, chosen);
        });
}

/// Populates the inspector contents inside `col`.
fn spawn_inspector_body(
    col: &mut ChildSpawnerCommands,
    bp: &Blueprint,
    pack: &Pack,
    chosen: Mineral,
) {
    let made = made_of(bp, pack, chosen);
    col.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(theme::S3),
            margin: UiRect::bottom(px(theme::S2)),
            ..default()
        },
        children![
            preview_badge(output_preview(bp, made), 56.0, false),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: px(0),
                    ..default()
                },
                children![
                    label(bp.name, Role::Body, Tone::Plain),
                    label(bp.summary, Role::Small, Tone::Muted),
                ]
            )
        ],
    ));
    if bp.inputs.iter().any(|i| {
        matches!(
            i.need,
            IngredientNeed::ChosenMineral | IngredientNeed::AnyMineral { .. }
        )
    }) {
        let ore_name = crate::craft::pack::called(&crate::craft::matter::Stuff::Mineral(made));
        col.spawn((
            Press::CycleMineral,
            Tip("Use the next ore carried"),
            frame(),
            Node {
                padding: UiRect::new(
                    px(theme::INSET),
                    px(theme::INSET),
                    px(theme::S1),
                    px(theme::S1),
                ),
                align_items: AlignItems::Center,
                column_gap: px(theme::S2),
                align_self: AlignSelf::FlexStart,
                ..default()
            },
            children![
                preview_badge(ItemPreview::Mineral(made), 24.0, false),
                label(format!("Ore: {ore_name}"), Role::Small, Tone::Plain),
                key_cap(ORE_KEY),
            ],
        ));
    }
    col.spawn(label("Requirements", Role::Small, Tone::Muted));
    for ing in bp.inputs {
        ingredient_row(col, ing.need, ing.count, pack, chosen);
    }
}

/// Spawns the actions on the focused recipe in `Holder::Deeds`, each with its key: Make, Make 5
/// and Make all with how many the pack covers, then the note. One the pack does not cover is
/// dimmed.
pub fn catalog_deeds(parent: &mut ChildSpawnerCommands, pack: &Pack, bench: &Bench) {
    let recipes = filtered_recipes(bench.category, pack, bench.bullet_mineral);
    let focused = recipes.get(bench.recipe_idx.min(recipes.len().saturating_sub(1)));
    let most = focused.map(|bp| max_craftable(bp, pack, bench.bullet_mineral));
    for bind in RECIPE_BINDS.iter().filter(|_| most.is_some()) {
        let (words, tone) = batch_words(bind, most.unwrap_or(0));
        parent.spawn((bind.press, action(bind.icon, &words, bind.code, tone)));
    }
    if !bench.note.is_empty() {
        let words = text(&bench.note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, (words, TextLayout::no_wrap())));
    }
}

/// Returns the words and the tone of the button of `bind` for a recipe the pack covers `most`
/// times: "Make", "Make 5", "Make all (12)". Making one is the primary action, and a button the
/// pack does not cover is dimmed.
pub fn batch_words(bind: &Bind, most: u16) -> (String, Tone) {
    let times = match bind.press {
        Press::CraftBatch(times) => times,
        _ => 1,
    };
    let words = match times {
        0 => format!("{} ({most})", bind.label),
        _ => bind.label.to_string(),
    };
    let tone = match (most >= times.max(1), times) {
        (false, _) => Tone::Muted,
        (true, 1) => Tone::Accent,
        (true, _) => Tone::Plain,
    };
    (words, tone)
}
