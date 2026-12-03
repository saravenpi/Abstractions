//! The hotbar under both Pack and Workshop panes: shows all 6 hotbar slots with 3D previews.
//! Each slot is a [`Spot`] of the pack, so the mouse drags to and from it as on the grid.

use bevy::prelude::*;

use super::bench::Bench;
use super::drag::Spot;
use super::glyph::{ROW, wear_bar};
use super::grid::bare;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::build::Place;
use crate::craft::gun::Gun;
use crate::craft::pack::{Pack, SLOTS, SlotEntry, called};
use crate::craft::wield::KEYS;
use crate::fauna::guide::show::clip;
use crate::ui::{Role, Selected, Tone, key_cap, label, line, text, theme};

/// Characters of small text the word for a tool or item in a slot shows.
pub const NAME: usize = 7;

/// Width in pixels of the wear bar of a slot.
pub const WEAR: f32 = 32.0;

/// Returns the node of a slot: a sixth of the row, its key and its contents on one line.
fn node() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        height: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        padding: UiRect::horizontal(px(theme::INSET)),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// What a slot says: its name, the line under it, the wear of its tool and whether that line warns.
type Words = (String, Option<String>, Option<f32>, bool);

/// Returns the words of an empty slot.
fn empty() -> Words {
    ("Empty".to_string(), None, None, false)
}

/// Returns the words of a slot holding the firearm `g`: its name and its rounds, warning when none
/// is loaded.
fn gun_words(g: &Gun) -> Words {
    let cap = g.kind.stats().capacity;
    (
        clip(&g.name(), NAME),
        Some(format!("{}/{cap}", g.loaded)),
        None,
        g.loaded == 0,
    )
}

/// Returns the words of the slot holding `entry` of `pack`, its tools worn as they are at `place`.
fn words(entry: Option<SlotEntry>, pack: &Pack, place: &Place) -> Words {
    match entry {
        Some(SlotEntry::Tool(id)) => pack.item(id).map_or_else(empty, |it| {
            (clip(&it.name(), NAME), None, Some(it.worn(place).0), false)
        }),
        Some(SlotEntry::Gun(id)) => pack.gun(id).map_or_else(empty, gun_words),
        Some(SlotEntry::Armor(id)) => pack.armor(id).map_or_else(empty, |a| {
            (clip(&a.name(), NAME), None, Some(a.wear), false)
        }),
        Some(SlotEntry::Stack { stuff, count, .. }) => (
            clip(called(&stuff), NAME),
            Some(format!("x{count}")),
            None,
            false,
        ),
        None => empty(),
    }
}

/// Spawns into `col` the name of a slot in `tone` and under it the wear bar of its tool or its
/// line.
fn caption(col: &mut ChildSpawner, (title, sub, wear, faint_sub): Words, tone: Tone) {
    col.spawn(label(title, Role::Small, tone));
    if let Some(worn) = wear {
        col.spawn((line(Role::Small), children![wear_bar(WEAR, worn)]));
    } else if let Some(s) = sub {
        let ink = if faint_sub {
            theme::TEXT_2
        } else {
            theme::ACCENT
        };
        col.spawn(text(s, Role::Small, ink));
    }
}

/// Spawns into `parent` the 3D picture of what a slot holds, or an empty square of its size.
fn picture(parent: &mut ChildSpawner, preview: Option<ItemPreview>) {
    if let Some(p) = preview {
        parent.spawn(preview_badge(p, ROW, false));
    } else {
        parent.spawn(Node {
            width: px(ROW),
            height: px(ROW),
            flex_shrink: 0.0,
            ..default()
        });
    }
}

/// Spawns one live hotbar slot for `pack.grid[at]`, lit when held or picked and tinted under the
/// pointer.
fn slot_bundle(at: usize, pack: &Pack, place: &Place, held: bool, picked: bool) -> impl Bundle {
    let entry = pack.grid[at];
    let preview = entry.as_ref().and_then(|e| ItemPreview::from_slot(pack, e));
    let said = words(entry, pack, place);
    let tone = if entry.is_some() {
        Tone::Plain
    } else {
        Tone::Muted
    };
    let spawn = SpawnWith(move |parent: &mut ChildSpawner| {
        parent.spawn(key_cap(KEYS[at]));
        picture(parent, preview);
        parent
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                ..default()
            })
            .with_children(|col| caption(col, said, tone));
    });
    (
        bare(Spot::Pack(at)),
        Selected(held || picked),
        node(),
        Children::spawn(spawn),
    )
}

/// Spawns all six hotbar slots under `parent` reading directly from `pack.grid[0..6]`.
pub fn slots_from_pack(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    bench: &Bench,
    place: &Place,
) {
    for at in 0..SLOTS {
        let held = at == pack.bar.held;
        let picked = bench.picked_slot == Some(at) || bench.selected_slot == Some(at);
        parent.spawn(slot_bundle(at, pack, place, held, picked));
    }
}
