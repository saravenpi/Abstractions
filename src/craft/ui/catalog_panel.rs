//! The chosen recipe of the Craft tab and of the Recipes guide: in the centre its name, its model
//! large, the ore it takes and each ingredient with how many the pack has of how many it takes;
//! in the detail panel the buttons that make it, with no key shown. The guide has `guide`.

use bevy::prelude::*;

use super::bench::Bench;
use super::catalog_result::takes_ore;
use super::catalog_ui::{filtered_recipes, output_preview, standing};
use super::click::Press;
use super::keys::{Bind, RECIPE_BINDS};
use super::link::{hint_row, track_button};
use super::models::ItemPreview;
use super::render3d::preview_badge;
use super::turn::Turning;
use crate::craft::build::catalog::{Blueprint, IngredientNeed};
use crate::craft::build::catalog_craft::{ingredient_have, ingredient_sample, max_craftable};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::build::hint::hint;
use crate::craft::build::station::Station;
use crate::craft::chest::stock;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::{Pack, called};
use crate::ui::{
    Icon, Line, Role, Tip, Tone, action_no_key, caps, column, empty_state, frame, label,
    notice_row, text, theme,
};
use crate::universe::PlanetRecord;

/// Returns the recipe chosen on the bench, among those its tab lists under its category with
/// `station` in reach, if it lists any.
pub(super) fn chosen(
    pack: &Pack,
    bench: &Bench,
    station: Option<Station>,
) -> Option<&'static Blueprint> {
    let listing = bench.listing(station);
    let recipes = filtered_recipes(listing, bench.category, pack, bench.bullet_mineral);
    let at = bench.recipe_idx.min(recipes.len().saturating_sub(1));
    recipes.get(at).copied()
}

/// Returns the words of an ingredient row: its name and how many the pack has of how many it
/// takes on one line, then where to get it when the pack is short. The name wraps.
fn need_words(
    need: &IngredientNeed,
    count: u16,
    pack: &Pack,
    chosen: Mineral,
    record: Option<&PlanetRecord>,
) -> impl Bundle {
    let have = ingredient_have(pack, need, chosen);
    let ok = have >= u32::from(count);
    let (name, _) = ingredient_sample(need, pack, chosen);
    let paint = [theme::TEXT_2, theme::ACCENT][usize::from(ok)];
    let top = Node {
        width: percent(100),
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(theme::S2),
        ..default()
    };
    let column = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let count = label(format!("{have} / {count}"), Role::Small, paint);
    let line = (top, children![text(name, Role::Small, Tone::Plain), count]);
    let under = hint_row(&hint(need, chosen, record), !ok);
    (column, children![line, under])
}

/// Spawns one ingredient row of what the recipe needs: the picture of the ingredient beside its
/// words.
fn ingredient_row(
    parent: &mut ChildSpawnerCommands,
    need: IngredientNeed,
    count: u16,
    seen: (&Pack, Mineral, Option<&PlanetRecord>),
) {
    let (pack, chosen, record) = seen;
    let (_, sample) = ingredient_sample(&need, pack, chosen);
    let row = Node {
        width: percent(100),
        flex_shrink: 0.0,
        padding: UiRect::all(px(theme::S2)),
        column_gap: px(theme::S2),
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let picture = preview_badge(ItemPreview::from_stuff(&sample), 28.0, false);
    let words = need_words(&need, count, pack, chosen, record);
    parent.spawn((
        row,
        BackgroundColor(theme::SLOT_EMPTY),
        children![picture, words],
    ));
}

/// The size in pixels of the turning model of the chosen recipe in the centre.
const MODEL: f32 = 128.0;

/// Returns the pill that takes the next ore carried for a recipe made of `made`.
fn ore_button(made: Mineral) -> impl Bundle {
    let node = Node {
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        padding: UiRect::horizontal(px(theme::INSET)),
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        align_self: AlignSelf::FlexStart,
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let ore = called(&Stuff::Mineral(made));
    (
        Press::CycleMineral,
        Tip("Use the next ore carried"),
        frame(),
        node,
        children![
            preview_badge(ItemPreview::Mineral(made), 24.0, false),
            label(format!("Ore: {ore}"), Role::Small, Tone::Plain),
        ],
    )
}

/// Spawns the top of the centre: the name of the chosen recipe, what it is, and its model large
/// and turning, or why there is none.
pub fn recipe_head(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (bench, station): (&Bench, Option<Station>),
) {
    let Some(bp) = chosen(pack, bench, station) else {
        let why = "Choose a recipe in the list, or another category over it.";
        parent.spawn(empty_state(Icon::Workshop, "No recipe chosen", why));
        return;
    };
    let made = made_of(bp, pack, bench.bullet_mineral);
    let stage = Node {
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let model = (
        Turning,
        preview_badge(output_preview(bp, made), MODEL, false),
    );
    let picture = (stage, children![model]);
    parent.spawn((
        column(percent(100), theme::S2),
        children![
            text(super::shelf::row_name(bp), Role::Body, Tone::Plain),
            text(bp.summary, Role::Small, theme::TEXT_2),
            picture,
        ],
    ));
}

/// Spawns the part of the centre that scrolls: where the chosen recipe stands, its ore, and each
/// ingredient, with where to find it on the world of `record` when the pack is short.
pub fn recipe_needs(
    parent: &mut ChildSpawnerCommands,
    (pack, bench, station): (&Pack, &Bench, Option<Station>),
    (cargo, record): (&Pack, Option<&PlanetRecord>),
) {
    let Some(bp) = chosen(pack, bench, station) else {
        return;
    };
    let pack = [pack, cargo][usize::from(stock::fitting(bp))];
    let mineral = bench.bullet_mineral;
    let made = made_of(bp, pack, mineral);
    let column = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    parent.spawn(column).with_children(|col| {
        let (icon, tone, words) = standing(bp, (pack, mineral));
        let words = stock::from_hold(bp, pack).unwrap_or(words);
        col.spawn(notice_row(icon, text(words, Role::Small, tone)));
        if takes_ore(bp) {
            col.spawn(ore_button(made));
        }
        col.spawn((Node::default(), Line(Role::Small), children![caps("Needs")]));
        for ing in bp.inputs {
            ingredient_row(col, ing.need, ing.count, (pack, mineral, record));
        }
    });
}

/// Spawns the bottom of the detail panel, which never scrolls: what the last action did, then
/// Make, Make 5 and Make all with how many the pack covers, and Track under them. One the pack
/// does not cover is dimmed.
pub fn catalog_deeds(
    parent: &mut ChildSpawnerCommands,
    (pack, cargo): (&Pack, &Pack),
    (bench, station): (&Bench, Option<Station>),
) {
    if !bench.note.is_empty() {
        let words = text(&bench.note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, words));
    }
    let Some(bp) = chosen(pack, bench, station) else {
        return;
    };
    let stock = [pack, cargo][usize::from(stock::fitting(bp))];
    let most = max_craftable(bp, stock, bench.bullet_mineral);
    let row = Node {
        width: percent(100),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S1),
        ..default()
    };
    parent.spawn(row).with_children(|row| {
        for bind in &RECIPE_BINDS {
            let (words, tone) = batch_words(bind, most);
            row.spawn((bind.press, action_no_key(bind.icon, &words, tone)));
        }
    });
    parent.spawn((Node::default(), children![track_button(bp, pack)]));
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
