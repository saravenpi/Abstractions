//! What the slot inspector shows of each kind of item: a tool, a firearm, an armour piece or a
//! stack.

use bevy::prelude::*;

use super::super::detail::BAR_LABEL;
use super::super::legend::Hint;
use super::super::models::ItemPreview;
use super::super::sheet::{blows, gauges, sheet};
use super::super::tune::{FULL_HARDNESS, FULL_STIFFNESS, FULL_STRENGTH, FULL_TOUGHNESS};
use super::{header, hint_row};
use crate::craft::build::Place;
use crate::craft::gun::load::round_hint;
use crate::craft::gun::reload::{LOAD_KEY, RELOAD_KEY};
use crate::craft::matter::{Material, Stuff};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry, called};
use crate::ui::units::fixed;
use crate::ui::{Role, Tone, label, meter, stat_in, text, theme};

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
        Stuff::Backpack(_) => vec![("Wear", "Shift click".into())],
        _ => Vec::new(),
    }
}

/// Renders four material property bars inside `parent`, their label column [`BAR_LABEL`] wide:
/// "Toughness" does not fit the column of a plain stat row, and its meter would start inside it.
fn material_bars(parent: &mut ChildSpawnerCommands, m: &Material) {
    let bar = |label_str, val: f32, full: f32, unit, dec| {
        let share = (val / full).clamp(0.0, 1.0);
        stat_in(
            BAR_LABEL,
            label_str,
            share,
            format!("{} {unit}", fixed(val, dec)),
        )
    };
    parent.spawn(bar("Hardness", m.hardness, FULL_HARDNESS, "Mohs", 1));
    parent.spawn(bar("Toughness", m.toughness, FULL_TOUGHNESS, "MPa", 2));
    parent.spawn(bar("Strength", m.strength, FULL_STRENGTH, "MPa", 0));
    parent.spawn(bar("Stiffness", m.stiffness, FULL_STIFFNESS, "GPa", 1));
}

/// Shows the tool `id` of `pack` held in slot `idx`: its condition at `place`, its gauges and the
/// life of its joint.
pub(super) fn inspect_tool(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (id, idx): (u32, usize),
    place: &Place,
) {
    let Some(item) = pack.item(id) else { return };
    let Some(preview) = ItemPreview::from_slot(pack, &SlotEntry::Tool(id)) else {
        return;
    };
    let slot_tag = if idx < BAR_SLOTS {
        format!("Hotbar slot {}", idx + 1)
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
    let Some(build) = item.build() else { return };
    let s = sheet(&build, item.intent(), place);
    for g in gauges(&s, item.intent()) {
        parent.spawn(stat_in(BAR_LABEL, g.label, g.share, g.value));
    }
    let life = format!("Joint life: {} blows", fixed(blows(s.life), 0));
    parent.spawn(label(life, Role::Small, Tone::Muted));
}

/// Shows the firearm `id` of `pack`: its rounds and mass, its velocity, damage and reload, and its
/// keys.
pub(super) fn inspect_gun(parent: &mut ChildSpawnerCommands, pack: &Pack, id: u32) {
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
    let row = |name, share: f32, value| stat_in(BAR_LABEL, name, share.clamp(0.0, 1.0), value);
    let speed = crate::ui::units::speed(f64::from(st.speed));
    parent.spawn(row("Velocity", st.speed / 200.0, speed));
    parent.spawn(row("Damage", st.damage / 100.0, fixed(st.damage, 0)));
    let reload = crate::ui::units::duration(f64::from(st.reload));
    parent.spawn(row("Reload", (1.0 - st.reload / 3.0).max(0.1), reload));
    let shoot: [Hint; 2] = [("Shoot", "Click".into()), ("Aim", "Right click".into())];
    let reload: [Hint; 2] = [
        ("Reload", RELOAD_KEY.into()),
        ("Next round", LOAD_KEY.into()),
    ];
    hint_row(parent, shoot.into_iter().chain(reload).collect());
}

/// Shows the armour piece `id` of `pack`: its slot and mass, its defense and its shield.
pub(super) fn inspect_armor(parent: &mut ChildSpawnerCommands, pack: &Pack, id: u32) {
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
    let row = |name, share: f32, value| stat_in(BAR_LABEL, name, share.clamp(0.0, 1.0), value);
    let defense = format!("{}%", (def * 100.0).round() as u32);
    parent.spawn(row("Defense", def / 0.84, defense));
    let shd = armor.shield_joules();
    if shd > 0.0 {
        parent.spawn(row(
            "Shield",
            shd / 550.0,
            format!("{} J", shd.round() as u32),
        ));
    }
    hint_row(parent, vec![("Wear", "Shift click".into())]);
}

/// Shows the stack of `count` items of `stuff` and `material`: its mass, where it is found, its
/// material and its keys.
pub(super) fn inspect_stack(
    parent: &mut ChildSpawnerCommands,
    stuff: &Stuff,
    material: &Material,
    count: u16,
) {
    let preview = ItemPreview::from_stuff(stuff);
    let kg = f32::from(count) * stuff.unit_mass();
    let sub = format!(
        "x{count} ({})  {}",
        crate::ui::units::mass(f64::from(kg)),
        stack_hint(stuff)
    );
    header(parent, preview, called(stuff), &sub);
    material_bars(parent, material);
    hint_row(parent, stack_keys(stuff));
}
