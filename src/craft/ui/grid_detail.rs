//! Slot detail inspector for the 24+6 grid view: large 3D thumbnail, properties, and source hints.
//! The details of an item end with a row of key hints: what a key or a click does with it.

use bevy::prelude::*;

use super::detail::{Detail, panel as legacy_panel};
use super::legend::{Hint, row};
use super::models::ItemPreview;
use super::render3d::preview_badge;
use super::sheet::{blows, gauges, sheet};
use super::tune::{FULL_HARDNESS, FULL_STIFFNESS, FULL_STRENGTH, FULL_TOUGHNESS};
use crate::craft::build::Place;
use crate::craft::gun::load::round_hint;
use crate::craft::gun::reload::{LOAD_KEY, RELOAD_KEY};
use crate::craft::matter::{Material, Stuff};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry, called};
use crate::ui::units::fixed;
use crate::ui::{Role, Tone, label, meter, stat, text, theme};

/// Returns where a stack item is found or what it is for, in the slot inspector. It names no key:
/// [`stack_keys`] gives the hints.
fn stack_hint(stuff: &Stuff) -> String {
    match *stuff {
        Stuff::Mineral(m) => m.where_found(),
        Stuff::Wood(_) => "Used for planks, chests, sticks and weapon stocks".to_string(),
        Stuff::Charge(_) => "Propellant for bullets, rounds and launcher shells".to_string(),
        Stuff::Bullet(_) => "Loads a pistol, a rifle, a shotgun or a carbine".to_string(),
        Stuff::Round(ammo, load) => round_hint(ammo, load),
        Stuff::Placeable(_) => "Placed from the hotbar where the robot looks".to_string(),
        Stuff::Backpack(_) => "Worn, it adds rows of slots".to_string(),
        Stuff::Tissue { .. } => "Organic binding and structural tool material".to_string(),
    }
}

/// Returns the hints of what a key or a click does with a stack item, or none.
fn stack_keys(stuff: &Stuff) -> Vec<Hint> {
    match *stuff {
        Stuff::Bullet(_) => vec![("Load the held gun", RELOAD_KEY.into())],
        Stuff::Round(..) => vec![("Pick it for the held gun", LOAD_KEY.into())],
        Stuff::Placeable(_) => vec![("Place the held one", "Right click".into())],
        Stuff::Backpack(_) => vec![("Wear", "Click".into())],
        _ => Vec::new(),
    }
}

/// Spawns the row of `hints` that ends the details of an item, if it has any.
fn hint_row(parent: &mut ChildSpawnerCommands, hints: Vec<Hint>) {
    if !hints.is_empty() {
        parent.spawn(row(hints));
    }
}

/// Renders four material property bars inside `parent`.
fn material_bars(parent: &mut ChildSpawnerCommands, m: &Material) {
    let bar = |label_str, val: f32, full: f32, unit, dec| {
        let share = (val / full).clamp(0.0, 1.0);
        stat(label_str, share, format!("{} {unit}", fixed(val, dec)))
    };
    parent.spawn(bar("Hardness", m.hardness, FULL_HARDNESS, "Mohs", 1));
    parent.spawn(bar("Toughness", m.toughness, FULL_TOUGHNESS, "MPa", 2));
    parent.spawn(bar("Strength", m.strength, FULL_STRENGTH, "MPa", 0));
    parent.spawn(bar("Stiffness", m.stiffness, FULL_STIFFNESS, "GPa", 1));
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
        parent.spawn(label(
            if idx < BAR_SLOTS {
                format!("Hotbar slot #{} (empty)", idx + 1)
            } else {
                format!("Pack slot #{} (empty)", idx - BAR_SLOTS + 1)
            },
            Role::Body,
            Tone::Muted,
        ));
        return;
    };
    match *entry {
        SlotEntry::Tool(id) => {
            let Some(item) = pack.item(id) else { return };
            let Some(preview) = ItemPreview::from_slot(pack, entry) else {
                return;
            };
            let slot_tag = if idx < BAR_SLOTS {
                format!("Hotbar slot #{}", idx + 1)
            } else {
                "Pack storage".to_string()
            };
            header(parent, preview, &item.name(), &slot_tag);
            let (worn, _) = item.worn(place);
            parent.spawn((
                Node {
                    margin: UiRect::bottom(px(theme::S2)),
                    column_gap: px(theme::S2),
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![
                    text("Condition", Role::Small, theme::TEXT_2),
                    meter(theme::span(2), (1.0 - worn).clamp(0.0, 1.0))
                ],
            ));
            if let Some(build) = item.build() {
                let s = sheet(&build, item.intent(), place);
                for g in gauges(&s, item.intent()) {
                    parent.spawn(stat(g.label, g.share, g.value));
                }
                parent.spawn(label(
                    format!(
                        "Joint life: {} blows",
                        crate::ui::units::fixed(blows(s.life), 0)
                    ),
                    Role::Small,
                    Tone::Muted,
                ));
            }
        }
        SlotEntry::Gun(id) => {
            let Some(gun) = pack.gun(id) else { return };
            let preview = ItemPreview::Gun(gun.kind, gun.barrel);
            let st = gun.kind.stats();
            let sub = format!(
                "{}/{} rounds  {}",
                gun.loaded,
                st.capacity,
                crate::ui::units::mass(f64::from(gun.mass()))
            );
            header(parent, preview, &gun.name(), &sub);
            parent.spawn(stat(
                "Velocity",
                (st.speed / 200.0).clamp(0.0, 1.0),
                crate::ui::units::speed(f64::from(st.speed)),
            ));
            parent.spawn(stat(
                "Damage",
                (st.damage / 100.0).clamp(0.0, 1.0),
                crate::ui::units::fixed(st.damage, 0),
            ));
            parent.spawn(stat(
                "Reload",
                (1.0 - st.reload / 3.0).clamp(0.1, 1.0),
                crate::ui::units::duration(f64::from(st.reload)),
            ));
            let shoot: [Hint; 2] = [("Shoot", "Click".into()), ("Aim", "Right click".into())];
            let reload: [Hint; 2] = [
                ("Reload", RELOAD_KEY.into()),
                ("Next round", LOAD_KEY.into()),
            ];
            hint_row(parent, shoot.into_iter().chain(reload).collect());
        }
        SlotEntry::Armor(id) => {
            let Some(armor) = pack.armor(id) else { return };
            let preview = ItemPreview::Armor {
                slot: armor.slot,
                mineral: armor.mineral,
                shielded: armor.shielded,
            };
            let sub = format!(
                "{} slot  {}",
                armor.slot.label(),
                crate::ui::units::mass(f64::from(armor.slot.mass_kg()))
            );
            header(parent, preview, &armor.name(), &sub);
            let def = armor.defense();
            parent.spawn(stat(
                "Defense",
                (def / 0.84).clamp(0.0, 1.0),
                format!("{}%", (def * 100.0).round() as u32),
            ));
            let shd = armor.shield_joules();
            if shd > 0.0 {
                parent.spawn(stat(
                    "Shield",
                    (shd / 550.0).clamp(0.0, 1.0),
                    format!("{} J", shd.round() as u32),
                ));
            }
            hint_row(parent, vec![("Wear", "Click".into())]);
        }
        SlotEntry::Stack {
            stuff,
            material,
            count,
        } => {
            let preview = ItemPreview::from_stuff(&stuff);
            let kg = f32::from(count) * stuff.unit_mass();
            let sub = format!(
                "x{count} ({})  {}",
                crate::ui::units::mass(f64::from(kg)),
                stack_hint(&stuff)
            );
            header(parent, preview, called(&stuff), &sub);
            material_bars(parent, &material);
            hint_row(parent, stack_keys(&stuff));
        }
    }
}
