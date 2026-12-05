//! The robot on the Pack tab: the row of what it wears over the grid, and its details while no
//! slot is chosen, as the map shows the world while nothing on it is selected.
//!
//! ```text
//! [Head] [Chest] [Legs] [Boots] [Back]      the worn row, in the centre
//!
//!          +--------+                       the details, on the right
//!          |  robot |
//!          +--------+
//! Robot
//! Health   [######]  100%
//! Shield   [###---]  460 / 920 J
//! Armour   [####--]  52%
//! Slots    [##----]  7 / 24
//! ```
//!
//! The numbers are written again only when one changes, so a recharging shield never redraws the
//! cells the mouse is dragging over.

use bevy::prelude::*;

use super::bag::back_face;
use super::bench::Held;
use super::doll::DollView;
use super::drag::Spot;
use super::grid::{Face, cell};
use super::models::ItemPreview;
use crate::condition::{Condition, PARTS, Part, Shield};
use crate::craft::armor::ArmorSlot;
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::ui::{sheet_title, stat, theme};

/// Width and height in pixels of the picture of the robot.
pub const DOLL: (f32, f32) = (144.0, 256.0);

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

/// What the details say of the robot while no slot is chosen.
pub const ROBOT: (&str, &str) = ("Robot", "Choose an item in the list or the grid.");

/// Returns the details of the robot, shown while no slot is chosen: its picture, turning, its
/// name and the holder of its numbers.
pub fn robot() -> impl Bundle {
    let stage = Node {
        width: percent(100),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let picture = Node {
        width: px(DOLL.0),
        height: px(DOLL.1),
        ..default()
    };
    let numbers = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let column = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        ..default()
    };
    (
        column,
        children![
            sheet_title(ROBOT.0, ROBOT.1),
            (stage, children![(DollView, picture)]),
            (Stats::default(), numbers)
        ],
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

/// Spawns the worn slots under `parent`, in one row: the four armour slots from the head down,
/// then the backpack slot. A piece dropped on its slot is worn, and Shift and a click take it
/// off. A slot the pointer `held` from shows empty.
pub fn worn(parent: &mut ChildSpawnerCommands, pack: &Pack, held: Option<Held>) {
    let lifted = |spot: Spot| held.is_some_and(|held| held.from == spot);
    for slot in ArmorSlot::ALL {
        let face = worn_face(pack, slot, lifted(Spot::Armor(slot)));
        parent.spawn(cell(Spot::Armor(slot), face, false));
    }
    let face = match lifted(Spot::Back) {
        true => back_face(&Pack::default()),
        false => back_face(pack),
    };
    parent.spawn(cell(Spot::Back, face, false));
}

/// Writes the numbers of the robot again when one of them changed.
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
