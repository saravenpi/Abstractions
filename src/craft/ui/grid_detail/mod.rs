//! Slot detail inspector for the 24+6 grid view: large 3D thumbnail, properties, and source hints.
//! The details of an item end with a row of key hints: what a key or a click does with it. What
//! each kind of item shows is in `kinds`.

mod kinds;

use bevy::prelude::*;

use super::detail::{Detail, panel as legacy_panel};
use super::legend::{Hint, row};
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::ui::{Role, Tone, label, theme};
use kinds::{inspect_armor, inspect_gun, inspect_stack, inspect_tool};

/// Spawns the row of `hints` that ends the details of an item, if it has any.
fn hint_row(parent: &mut ChildSpawnerCommands, hints: Vec<Hint>) {
    if !hints.is_empty() {
        parent.spawn(row(hints));
    }
}

/// Spawns header (64px 3D thumbnail, item title, subtitle) in the inspector.
fn header(parent: &mut ChildSpawnerCommands, preview: ItemPreview, title: &str, subtitle: &str) {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S3),
        margin: UiRect::bottom(px(theme::S3)),
        ..default()
    };
    let words = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    parent.spawn(row).with_children(|r| {
        r.spawn(preview_badge(preview, 64.0, false));
        r.spawn(words).with_children(|w| {
            w.spawn(label(title, Role::Body, Tone::Plain));
            w.spawn(label(subtitle, Role::Small, Tone::Muted));
        });
    });
}

/// Returns what the inspector says of the empty slot `idx`.
fn empty(idx: usize) -> String {
    if idx < BAR_SLOTS {
        format!("Hotbar slot #{} (empty)", idx + 1)
    } else {
        format!("Pack slot #{} (empty)", idx - BAR_SLOTS + 1)
    }
}

/// Renders details for explicitly selected slot `slot_idx`, or delegates to `legacy_panel`.
pub fn inspect_slot(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    slot_idx: Option<usize>,
    place: &Place,
    fallback: Option<&Detail>,
) {
    let Some(idx) = slot_idx else {
        legacy_panel(parent, fallback);
        return;
    };
    let Some(entry) = pack.grid.get(idx).and_then(|s| s.as_ref()) else {
        parent.spawn(label(empty(idx), Role::Body, Tone::Muted));
        return;
    };
    match *entry {
        SlotEntry::Tool(id) => inspect_tool(parent, pack, (id, idx), place),
        SlotEntry::Gun(id) => inspect_gun(parent, pack, id),
        SlotEntry::Armor(id) => inspect_armor(parent, pack, id),
        SlotEntry::Stack {
            stuff,
            material,
            count,
        } => inspect_stack(parent, &stuff, &material, count),
    }
}
