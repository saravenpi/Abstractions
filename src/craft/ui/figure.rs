//! The figure of the pack screen: the picture of the robot with what it wears around it, and its
//! numbers under it.
//!
//! ```text
//! [Head ]  +--------+
//! [Chest]  |  robot |  [Back]
//! [Legs ]  |        |
//! [Boots]  +--------+
//!            Turn [Drag]
//! Health   [######]  100%
//! Shield   [###---]  460 / 920 J
//! Armour   [####--]  52%
//! Slots    [##----]  7 / 24
//! ```
//!
//! Each armor slot stands beside the part of the body it covers, the backpack slot by the back.
//! The numbers are written again only when one changes, so a recharging shield never redraws the
//! cells the mouse is dragging over.

use bevy::prelude::*;

use super::bag::back_face;
use super::bench::Held;
use super::doll::DollView;
use super::drag::Spot;
use super::grid::{CELL, Face, cell};
use super::models::ItemPreview;
use super::view::Holder;
use crate::condition::{Condition, PARTS, Part, Shield};
use crate::craft::armor::ArmorSlot;
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::ui::{Tip, stat, theme};

/// Width in pixels of the figure: an armor slot, the picture and the backpack slot, on the grid.
pub const FIGURE: f32 = theme::span(4);

/// Width and height in pixels of the picture of the robot.
pub const DOLL: (f32, f32) = (144.0, 256.0);

/// Top of each armor slot beside the picture, in pixels: head, chest, legs, boots.
const TOPS: [f32; 4] = [4.0, 68.0, 132.0, 196.0];

/// The numbers under the figure, with what they showed last.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Stats(Option<Reading>);

/// The numbers of the robot as the figure prints them, in whole units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Reading {
    /// Integrity of the frame, in percent.
    health: u32,
    /// Shield energy now and at most, in joules.
    shield: (u32, u32),
    /// Mean defense of the worn armor over the body, in percent.
    armor: u32,
    /// Storage slots in use, and how many the pack has.
    slots: (usize, usize),
}

impl Reading {
    /// Reads the numbers of the robot that carries `pack`.
    fn of(pack: &Pack, condition: &Condition, shield: Option<&Shield>) -> Self {
        let defense = Part::ALL.into_iter().map(|part| pack.defense_for(part));
        let percent = |share: f32| (share * 100.0).round() as u32;
        let joules = |energy: f32| energy.round() as u32;
        Self {
            health: percent(condition.integrity()),
            shield: shield.map_or((0, 0), |shield| (joules(shield.now), joules(shield.max))),
            armor: percent(defense.sum::<f32>() / PARTS as f32),
            slots: (
                pack.grid.iter().skip(BAR_SLOTS).flatten().count(),
                pack.capacity().saturating_sub(BAR_SLOTS),
            ),
        }
    }

    /// Spawns one stat row per number under `rows`.
    fn rows(self, rows: &mut ChildSpawnerCommands) {
        let share = |part: f32, whole: f32| part / whole.max(1.0);
        let (now, most) = self.shield;
        let charge = match most {
            0 => "none worn".to_string(),
            _ => format!("{now} / {most} J"),
        };
        let (used, room) = self.slots;
        let health = self.health as f32;
        rows.spawn(stat("Health", health / 100.0, format!("{}%", self.health)));
        rows.spawn(stat("Shield", share(now as f32, most as f32), charge));
        rows.spawn(stat(
            "Armour",
            self.armor as f32 / 100.0,
            format!("{}%", self.armor),
        ));
        rows.spawn(stat(
            "Slots",
            share(used as f32, room as f32),
            format!("{used} / {room}"),
        ));
    }
}

/// Returns a node placed `left` and `top` pixels inside the box of the figure.
fn placed(left: f32, top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        ..default()
    }
}

/// Returns the node that covers the box of the figure, for the slots placed around the picture.
fn around() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        ..placed(0.0, 0.0)
    }
}

/// Returns the figure, empty: the picture of the robot, the holder of the slots around it, the
/// hint that a drag turns the robot and the holder of the numbers under it.
pub fn figure() -> impl Bundle {
    let column = Node {
        width: px(FIGURE),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let frame = Node {
        width: percent(100),
        height: px(DOLL.1),
        flex_shrink: 0.0,
        ..default()
    };
    let picture = Node {
        width: px(DOLL.0),
        height: px(DOLL.1),
        ..placed(CELL + theme::S3, 0.0)
    };
    let numbers = Node {
        flex_direction: FlexDirection::Column,
        margin: UiRect::top(px(theme::S3)),
        ..default()
    };
    let robot = (
        frame,
        children![(DollView, picture), (Holder::Worn, around())],
    );
    (
        column,
        children![robot, super::spin::hint(), (Stats::default(), numbers)],
    )
}

/// Returns what the armor slot `slot` shows: the piece worn there with its defense, or the name
/// of the body part while none is worn or the pointer holds it.
pub(super) fn worn_face(pack: &Pack, slot: ArmorSlot, lifted: bool) -> Face {
    let tag = match slot {
        ArmorSlot::Head => "Head",
        ArmorSlot::Chest => "Chest",
        ArmorSlot::Legs => "Legs",
        ArmorSlot::Boots => "Boots",
    };
    let Some(armor) = pack.equipped_armor(slot).filter(|_| !lifted) else {
        return Face {
            tag: Some(tag),
            ..default()
        };
    };
    let defense = (armor.defense() * 100.0).round() as u32;
    Face {
        preview: Some(ItemPreview::Armor {
            slot: armor.slot,
            mineral: armor.mineral,
            shielded: armor.shielded,
        }),
        badge: Some((format!("{defense}%"), theme::ACCENT)),
        tip: format!("{}, {defense}% defense", armor.name()),
        ..default()
    }
}

/// Spawns the slots around the picture under `parent`: the four armor slots down its left side,
/// each beside its body part, and the backpack slot on its right at the height of the back. A
/// backpack put on that slot is worn, and Shift and a click take it off. A slot the pointer
/// `held` from shows empty.
pub fn worn(parent: &mut ChildSpawnerCommands, pack: &Pack, held: Option<Held>) {
    let lifted = |spot: Spot| held.is_some_and(|held| held.from == spot);
    for (slot, top) in ArmorSlot::ALL.into_iter().zip(TOPS) {
        let face = worn_face(pack, slot, lifted(Spot::Armor(slot)));
        let shown = cell(Spot::Armor(slot), face, false);
        parent.spawn((placed(0.0, top), children![shown]));
    }
    let face = match lifted(Spot::Back) {
        true => back_face(&Pack::default()),
        false => back_face(pack),
    };
    let back = cell(Spot::Back, face, false);
    let why = Tip("Backpack: put one here to wear it, Shift click to take it off");
    parent.spawn((placed(FIGURE - CELL, TOPS[1]), children![(back, why)]));
}

/// Writes the numbers under the figure again when one of them changed.
pub(super) fn stats(
    (pack, condition): (Res<Pack>, Res<Condition>),
    shield: Option<Res<Shield>>,
    mut holders: Query<(Entity, &mut Stats)>,
    mut commands: Commands,
) {
    let now = Reading::of(&pack, &condition, shield.as_deref());
    for (entity, mut shown) in &mut holders {
        if shown.0 == Some(now) {
            continue;
        }
        shown.0 = Some(now);
        let mut holder = commands.entity(entity);
        holder.despawn_children();
        holder.with_children(|rows| now.rows(rows));
    }
}
