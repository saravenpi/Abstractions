//! The recipes of the Craft tab and of the Recipes guide: the category pills, which recipes a
//! list shows, the picture of what each one makes, and where each one stands with the pack.

use bevy::prelude::*;

use super::bench::Listing;
use super::click::Press;
use super::models::ItemPreview;
use crate::craft::arms::form_of;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, Category, catalog};
use crate::craft::build::catalog_craft::{ingredient_have, ingredient_sample, max_craftable};
use crate::craft::build::learn::{Shelf, goal_words, shelf};
use crate::craft::build::rank::{almost, place};
use crate::craft::build::{Figure, Look};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::Pack;
use crate::ui::{Icon, Role, Selected, Tone, frame, label, theme};

/// Returns the recipes `listing` shows under `category` for `pack` with the `chosen` mineral,
/// what can be made first, see [`place`]. The Craft tab shows the known recipes that can be made
/// where the robot stands; the guide shows every known recipe and the goals.
pub fn filtered_recipes(
    listing: Listing,
    category: Category,
    pack: &Pack,
    chosen: Mineral,
) -> Vec<&'static Blueprint> {
    let mut listed: Vec<_> = catalog()
        .iter()
        .filter(|bp| listing.lists(&pack.book, bp))
        .filter(|bp| match category {
            Category::All => true,
            Category::Craftable => max_craftable(bp, pack, chosen) > 0,
            Category::Tools => false,
            other => bp.category == other,
        })
        .collect();
    listed.sort_by_key(|bp| place(bp, pack, chosen));
    listed
}

/// Resolves the canonical 3D preview of `bp`'s produced item, made of `chosen`: pass the mineral
/// `catalog_ore::made_of` names, so the preview shows the item the craft makes.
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
            ItemPreview::Tool(
                Look::of(&build, form.intent, Some(&head), Some(&shaft)),
                Some(chosen),
            )
        })
}

/// Returns the pill of category `cat`, chosen when it is the `active` one.
fn category_pill(cat: Category, active: Category) -> impl Bundle {
    let node = Node {
        height: px(theme::ROW_HEIGHT),
        padding: UiRect::horizontal(px(theme::INSET)),
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let tone = [Tone::Muted, Tone::Plain][usize::from(cat == active)];
    (
        Press::Category(cat),
        frame(),
        Selected(cat == active),
        node,
        children![label(cat.label(), Role::Small, tone)],
    )
}

/// Spawns the pills of the categories `shown`, which wrap to more lines on a narrow shelf.
pub fn categories(parent: &mut ChildSpawnerCommands, active: Category, shown: &[Category]) {
    let bar = Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S1),
        margin: UiRect::bottom(px(theme::S3)),
        ..default()
    };
    parent.spawn(bar).with_children(|row| {
        for cat in shown {
            row.spawn(category_pill(*cat, active));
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
/// and the words. A goal says what to carry to learn it, one the pack covers says how many it can
/// make, one a find away says it is almost there, and any other says what is missing. The icon
/// and the words tell them apart, not a colour.
pub fn standing(bp: &Blueprint, (pack, chosen): (&Pack, Mineral)) -> (Icon, Tone, String) {
    if shelf(&pack.book, bp) == Shelf::Goal {
        return (Icon::Star, Tone::Muted, goal_words(bp, pack));
    }
    match max_craftable(bp, pack, chosen) {
        0 if almost(bp, pack, chosen) => {
            let words = lacking(bp, pack, chosen).replacen("Needs", "Almost: needs", 1);
            (Icon::Plus, Tone::Plain, words)
        }
        0 => (Icon::Danger, Tone::Muted, lacking(bp, pack, chosen)),
        most => (Icon::Check, Tone::Plain, format!("Can make {most}")),
    }
}
