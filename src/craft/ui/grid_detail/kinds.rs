//! What the details show of each kind of item: a tool, a firearm, an armour piece or a stack.
//! What can be done with it is not said here: the buttons under the details do it.

use bevy::prelude::*;

use super::super::lines::stack_signature;
use super::super::models::ItemPreview;
use super::super::sheet::{armor_gauges, blows, gauges, sheet};
use super::super::tune::{FULL_HARDNESS, FULL_STIFFNESS, FULL_STRENGTH, FULL_TOUGHNESS};
use super::{BAR_LABEL, header};
use crate::craft::build::{Place, WEAR_BITES};
use crate::craft::gun::load::round_hint;
use crate::craft::matter::{Device, Material, Stuff};
use crate::craft::pack::{Pack, SlotEntry, called};
use crate::ui::units::fixed;
use crate::ui::{Role, Tone, label, stat_in};

/// Returns where a stack item is found or what it is for.
fn stack_hint(stuff: &Stuff) -> String {
    match *stuff {
        Stuff::Mineral(m) => m.where_found(),
        Stuff::Wood(_) => "Used for planks, chests, sticks and weapon stocks".to_string(),
        Stuff::Charge(_) => "Propellant for bullets, rounds and launcher shells".to_string(),
        Stuff::Bullet(_) => "Loads a pistol, a rifle, a shotgun or a carbine".to_string(),
        Stuff::Round(ammo, load) => round_hint(ammo, load),
        Stuff::Placeable(_) => "Placed from the hotbar where the robot looks".to_string(),
        Stuff::Backpack(_) => "Worn, it adds rows of slots".to_string(),
        Stuff::Fitting(_) => "Fitted to a mount of the ship from its hold".to_string(),
        Stuff::Glowcap => {
            "Picked from giant cave fungi. Binds a joint when the robot mends".to_string()
        }
        Stuff::Device(Device::Flashlight) => "Held, it lights where the robot looks".to_string(),
        Stuff::Device(Device::Cell) => "Powers the flashlight and the breaker".to_string(),
        Stuff::Device(Device::Breaker) => {
            "Held on the ground, it breaks it on the power of the cells".to_string()
        }
        Stuff::Device(Device::Blast) => {
            "Laid on the ground, it blows a hole after its fuse burns".to_string()
        }
        Stuff::Tissue { .. } => "Organic binding and structural tool material".to_string(),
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

/// Shows the tool `id` of `pack`, which lies where `found` says: its gauges, and the condition
/// and the life of its edge at `place` when its head has one.
pub(super) fn inspect_tool(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (id, found): (u32, &str),
    place: &Place,
) {
    let Some(item) = pack.item(id) else { return };
    let Some(preview) = ItemPreview::from_slot(pack, &SlotEntry::Tool(id)) else {
        return;
    };
    let under = format!("Tool, {found}");
    header(parent, preview, &item.name(), &under);
    if let Some(worn) = item.worn(place) {
        parent.spawn(super::super::worn::row(worn));
    }
    let Some(build) = item.build() else { return };
    let s = sheet(&build, item.intent(), place);
    for g in gauges(&s, item.intent()) {
        parent.spawn(stat_in(BAR_LABEL, g.label, g.share, g.value));
    }
    if let Some(life) = s.life.filter(|_| WEAR_BITES) {
        let life = format!("Edge life: {} blows", fixed(blows(life), 0));
        parent.spawn(label(life, Role::Small, Tone::Muted));
    }
}

/// Shows the firearm `id` of `pack`, which lies where `found` says: its rounds and mass, its
/// velocity, damage and reload.
pub(super) fn inspect_gun(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (id, found): (u32, &str),
) {
    let Some(gun) = pack.gun(id) else { return };
    let preview = ItemPreview::Gun(gun.kind, gun.barrel);
    let st = gun.kind.stats();
    let sub = format!(
        "{}/{} rounds, {}, {}",
        gun.loaded,
        st.capacity,
        crate::ui::units::mass(f64::from(gun.mass())),
        found
    );
    header(parent, preview, &gun.name(), &sub);
    let row = |name, share: f32, value| stat_in(BAR_LABEL, name, share.clamp(0.0, 1.0), value);
    let speed = crate::ui::units::speed(f64::from(st.speed));
    parent.spawn(row("Velocity", st.speed / 200.0, speed));
    parent.spawn(row("Damage", st.damage / 100.0, fixed(st.damage, 0)));
    let reload = crate::ui::units::duration(f64::from(st.reload));
    parent.spawn(row("Reload", (1.0 - st.reload / 3.0).max(0.1), reload));
}

/// Shows the armour piece `id` of `pack`, which lies where `found` says: where it is worn and
/// its mass, its defense and its shield.
pub(super) fn inspect_armor(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (id, found): (u32, &str),
) {
    let Some(armor) = pack.armor(id) else { return };
    let preview = ItemPreview::Armor {
        slot: armor.slot,
        mineral: armor.mineral,
        shielded: armor.shielded,
    };
    let sub = format!(
        "Worn on the {}, {}, {}",
        armor.slot.label().to_lowercase(),
        crate::ui::units::mass(f64::from(armor.mass())),
        found
    );
    header(parent, preview, &armor.name(), &sub);
    for bar in armor_gauges(armor) {
        parent.spawn(stat_in(BAR_LABEL, bar.label, bar.share, bar.value));
    }
}

/// Shows the stack of `count` items of `stuff` and `material`, which lies where `found` says: its
/// mass, where it is found and its material.
pub(super) fn inspect_stack(
    parent: &mut ChildSpawnerCommands,
    (stuff, material): (&Stuff, &Material),
    (count, found): (u16, &str),
) {
    let preview = ItemPreview::from_stuff(stuff);
    let kg = f32::from(count) * stuff.unit_mass();
    let mass = crate::ui::units::mass(f64::from(kg));
    let sub = format!(
        "\u{d7}{count}, {}, {mass}, {}",
        stack_signature(stuff),
        found
    );
    header(parent, preview, called(stuff), &sub);
    parent.spawn(label(stack_hint(stuff), Role::Small, Tone::Muted));
    material_bars(parent, material);
}
