//! The action of the held gun beside the hotbar: loading the next kind of round it can fire, with
//! the key that does it, "Load fire bullets Y". It sits right of the six slots in a node of its
//! own, so the slots never move when it shows. Over it stands the kind of round the gun loads now
//! and how many of it the pack still holds, "Fire bullets: 34 spare". A held flashlight or breaker
//! shows the charge of its cell there instead, "Cell 64%: 3 spare".

use bevy::prelude::*;

use super::hotbar::SIDE;
use crate::craft::flashlight::held;
use crate::craft::gun::load::{Load, round_name};
use crate::craft::gun::next::next_load;
use crate::craft::gun::reload::LOAD_KEY;
use crate::craft::matter::{Device, Stuff};
use crate::craft::pack::power::holds;
use crate::craft::pack::{Pack, SLOTS};
use crate::ui::{Role, key_hint, label, theme};

/// Returns the words of the action for the held gun of `pack`: loading the next kind of round it
/// fires and the pack holds, "Load fire bullets". A gun with no other kind to load has none.
pub fn rounds_line(pack: &Pack) -> Option<String> {
    let gun = pack.held_gun()?;
    let next = next_load(pack, gun)?;
    Some(format!("Load {}s", round_name(gun.kind.stats().ammo, next)))
}

/// Returns the charge of the cell in the held flashlight or breaker of `pack` and the cells the
/// pack holds, "Cell 64%: 3 spare", or why it has no power. Nothing without either in the hand.
pub fn cell_line(pack: &Pack) -> Option<String> {
    if !held(pack) && !holds(pack, Device::Breaker) {
        return None;
    }
    let spare = pack.count_of(&Stuff::Device(Device::Cell));
    Some(match (pack.cell, spare) {
        (0, 0) => "No cell: make lead cells at a workbench".to_string(),
        (0, _) => format!("No cell in it: {spare} spare"),
        (charge, _) => format!("Cell {charge}%: {spare} spare"),
    })
}

/// Returns the kind of round the held gun of `pack` loads at its next reload and how many of it
/// the pack holds outside the gun, "Fire bullets: 34 spare", or for a held flashlight its
/// [`cell_line`]. Nothing without a gun or a flashlight in the hands.
pub fn spare_line(pack: &Pack) -> Option<String> {
    let Some(gun) = pack.held_gun() else {
        return cell_line(pack);
    };
    let ammo = gun.kind.stats().ammo;
    let plain = || {
        ammo.minerals()
            .iter()
            .map(|m| pack.count_of(&ammo.stuff(*m)))
    };
    let spare: u32 = match gun.pick {
        Load::Plain => plain().sum(),
        load => pack.count_of(&Stuff::Round(ammo, load)),
    };
    let name = round_name(ammo, gun.pick);
    let mut letters = name.chars();
    let first = letters.next()?.to_uppercase();
    Some(format!("{first}{}s: {spare} spare", letters.as_str()))
}

/// Returns the place of the action: right of the six slots and the gaps between them, centred on
/// their height.
fn beside() -> Node {
    let row = SLOTS as f32 * SIDE + (SLOTS as f32 - 1.0) * theme::S2;
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        margin: UiRect::left(px(row / 2.0 + theme::S3)),
        height: px(SIDE),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: px(theme::S1),
        ..default()
    }
}

/// Spawns under `parent` the rounds of the held gun of `pack`, beside the slots: the kind it loads
/// with what is spare, then the action that changes it when there is another kind to load.
pub(super) fn action(parent: &mut ChildSpawnerCommands, pack: &Pack) {
    let Some(spare) = spare_line(pack) else {
        return;
    };
    parent.spawn(beside()).with_children(|lines| {
        lines.spawn(label(spare, Role::Small, theme::TEXT));
        if let Some(words) = rounds_line(pack) {
            lines.spawn(key_hint(words, LOAD_KEY));
        }
    });
}
