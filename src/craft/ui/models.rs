//! Canonical 3D thumbnail identity covering every craftable tool, gun, mineral, and supply.

use bevy::prelude::*;

use super::models_geom::armor_tris;
use crate::craft::armor::ArmorSlot;
use crate::craft::build::{Figure, Look};
use crate::craft::gun::GunKind;
use crate::craft::gun::mesh::gun_tris;
use crate::craft::matter::{ChargeKind, Class, Device, Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::model::{Fit, Skin, Tri, goods, set, stones, tools};
use crate::craft::pack::{Item, Pack, SlotEntry};

/// High-bit namespace mask preventing collisions with UI bitmap handles.
const KIND_MASK: u64 = 0x3C00_0000_0000_0000;

/// Canonical 3D item variant rendered into isometric UI preview images.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemPreview {
    /// A hand tool: its look, and the stone of its head when it is of stone.
    Tool(Look, Option<Mineral>),
    /// Crafted flintlock pistol or mineral rifle with mineral barrel accent.
    Gun(GunKind, Mineral),
    /// Surface or underground mineral ore crystal.
    Mineral(Mineral),
    /// Timber, milled plank, stick, or charcoal piece.
    Wood(WoodKind),
    /// Propellant powder pouch.
    Charge(ChargeKind),
    /// Mineral-tipped bullet cartridge.
    Bullet(Mineral),
    /// Placeable storage chest or torch.
    Placeable(PlaceableKind),
    /// Organic hide, bone, antler, shell, or horn.
    Tissue(Class),
    /// A flashlight or a lead cell.
    Device(Device),
    /// Crafted mineral plate or shielded Aegis armor piece.
    Armor {
        /// Body slot this armor covers.
        slot: ArmorSlot,
        /// Primary mineral plating.
        mineral: Mineral,
        /// True for shielded Aegis armor with cyan emitter trim.
        shielded: bool,
    },
}

impl ItemPreview {
    /// Resolves a 3D preview descriptor from a [`Stuff`] stack variant.
    pub fn from_stuff(stuff: &Stuff) -> Self {
        match *stuff {
            Stuff::Mineral(m) => ItemPreview::Mineral(m),
            Stuff::Wood(w) => ItemPreview::Wood(w),
            Stuff::Charge(c) => ItemPreview::Charge(c),
            Stuff::Bullet(m) => ItemPreview::Bullet(m),
            Stuff::Round(_, load) => ItemPreview::Bullet(load.core().unwrap_or(Mineral::Basalt)),
            Stuff::Placeable(p) => ItemPreview::Placeable(p),
            Stuff::Backpack(_) => ItemPreview::Tissue(Class::Hide),
            Stuff::Fitting(_) => ItemPreview::Placeable(PlaceableKind::Chest),
            Stuff::Glowcap => ItemPreview::Tissue(Class::Gland),
            Stuff::Device(d) => ItemPreview::Device(d),
            Stuff::Tissue { class, .. } => ItemPreview::Tissue(class),
        }
    }

    /// Returns the preview of the tool `item`: its look and the stone of its head.
    pub fn from_tool(item: &Item) -> Option<Self> {
        let design = &item.recipe.design;
        let head = design
            .of
            .get(1)
            .and_then(|at| item.recipe.stuff.get(usize::from(*at)));
        let stone = match head {
            Some(Stuff::Mineral(stone)) => Some(*stone),
            _ => None,
        };
        Some(ItemPreview::Tool(item.shape()?, stone))
    }

    /// Resolves a 3D preview descriptor for inventory `entry` in `pack`.
    pub fn from_slot(pack: &Pack, entry: &SlotEntry) -> Option<Self> {
        match *entry {
            SlotEntry::Tool(id) => Self::from_tool(pack.item(id)?),
            SlotEntry::Gun(id) => {
                let gun = pack.gun(id)?;
                Some(ItemPreview::Gun(gun.kind, gun.barrel))
            }
            SlotEntry::Armor(id) => {
                let armor = pack.armor(id)?;
                Some(ItemPreview::Armor {
                    slot: armor.slot,
                    mineral: armor.mineral,
                    shielded: armor.shielded,
                })
            }
            SlotEntry::Stack { stuff, .. } => Some(Self::from_stuff(&stuff)),
        }
    }

    /// Returns a collision-free 48-bit discriminant + payload key under `KIND_MASK`.
    pub fn code(&self) -> u64 {
        let tag = match *self {
            ItemPreview::Tool(look, stone) => {
                let stone = stone.map_or(0, |stone| stone as u64 + 1);
                (1 << 36) | (stone << 16) | u64::from(look.code())
            }
            ItemPreview::Gun(k, m) => (2 << 36) | ((k as u64) << 16) | (m as u64),
            ItemPreview::Mineral(m) => (3 << 36) | (m as u64),
            ItemPreview::Wood(w) => (4 << 36) | (w as u64),
            ItemPreview::Charge(c) => (5 << 36) | (c as u64),
            ItemPreview::Bullet(m) => (6 << 36) | (m as u64),
            ItemPreview::Placeable(p) => (7 << 36) | (p as u64),
            ItemPreview::Tissue(c) => (8 << 36) | (c as u64),
            ItemPreview::Device(d) => (10 << 36) | (d as u64),
            ItemPreview::Armor {
                slot,
                mineral,
                shielded,
            } => (9 << 36) | ((slot as u64) << 17) | (u64::from(shielded) << 16) | (mineral as u64),
        };
        KIND_MASK | tag
    }

    /// Returns the model of this item: the one the hand holds and the ground shows.
    pub fn tris(self) -> Vec<Tri> {
        match self {
            ItemPreview::Tool(look, stone) => leant(look.figure, stone),
            ItemPreview::Gun(kind, barrel) => gun_tris(kind, barrel),
            ItemPreview::Mineral(mineral) => stones::stone(mineral),
            ItemPreview::Wood(kind) => goods::wood(kind),
            ItemPreview::Tissue(class) => goods::tissue(class),
            ItemPreview::Charge(charge) => goods::charge(Skin::matte(dust(charge))),
            ItemPreview::Bullet(tip) => goods::bullet(Skin::metal(stones::skin(tip).rgb)),
            ItemPreview::Placeable(kind) => placeable(kind),
            ItemPreview::Device(kind) => goods::device(kind),
            ItemPreview::Armor {
                slot,
                mineral,
                shielded,
            } => armor_tris(slot, mineral, shielded),
        }
    }
}

/// Returns the model of a tool of `figure` with a head of `stone`, leant across its picture with its
/// flat to the eye, so a long tool fills the square.
fn leant(figure: Option<Figure>, stone: Option<Mineral>) -> Vec<Tri> {
    let mut tris = tools::tool(figure.unwrap_or(Figure::Knife), tools::head(stone), None);
    let lean = Quat::from_rotation_y(0.68) * Quat::from_rotation_z(-0.8);
    set(&mut tris, &Fit::turned(lean, Vec3::ZERO));
    tris
}

/// Returns the linear RGB of the dust of the powder `charge`.
fn dust(charge: ChargeKind) -> [f32; 3] {
    match charge {
        ChargeKind::SparkPowder => [0.52, 0.56, 0.62],
        ChargeKind::BrimstonePowder => [0.92, 0.80, 0.14],
    }
}

/// Returns the model of the placeable `kind`; a workbench is the one that stands in the world, at
/// half its size.
fn placeable(kind: PlaceableKind) -> Vec<Tri> {
    match kind {
        PlaceableKind::Chest => goods::chest(),
        PlaceableKind::Torch => goods::torch(),
        PlaceableKind::Workbench => {
            let mut tris = crate::craft::chest::bench_tris();
            set(&mut tris, &Fit::sized(Vec3::splat(0.5), Vec3::ZERO));
            tris
        }
    }
}
