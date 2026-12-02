//! What a body wears and how it shows: the armor in its four slots and the backpack on its back.
//!
//! Every body carries an [`Outfit`] on its root. The body of the player at this machine copies it
//! from the pack; whatever draws another body writes the one it was told. When an outfit changes,
//! [`fit`] takes the old pieces off and hangs the new ones on the segments they cover, as children,
//! so they move with the limbs and are hidden, mirrored and despawned with them.

use bevy::prelude::*;

use super::animate::Skeleton;
use super::looks::Looks;
use super::mesh::{Soup, Tones, armor, bag};
use super::own::Own;
use super::rig::Seg;
use super::{AvatarPose, Mode};
use crate::craft::Pack;
use crate::craft::armor::ArmorSlot;
use crate::craft::matter::{Bag, Mineral};
use crate::craft::pack::tune::STONE_TONES;

/// Number of bytes an outfit takes on the wire: one for each armor slot, one for the backpack.
pub const OUTFIT_BYTES: usize = 5;

/// Bit of an armor byte set for a shielded piece.
const SHIELDED: u8 = 0x80;

/// A worn armor piece as it shows: what it is forged from, and whether it carries a shield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plating {
    /// The mineral of its plates.
    pub mineral: Mineral,
    /// True for a shielded Aegis piece, which wears a cyan trim.
    pub shielded: bool,
}

/// What a body wears, on its root.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outfit {
    /// The armor in each slot, in the order of [`ArmorSlot::ALL`].
    pub armor: [Option<Plating>; 4],
    /// The backpack on the back.
    pub bag: Option<Bag>,
}

/// What a worn piece is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wear {
    /// A part of the armor of this slot.
    Armor(ArmorSlot),
    /// The backpack.
    Bag,
}

/// Marks a piece a body wears: a mesh that is a child of the segment it covers.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// The root of the body that wears it.
    pub body: Entity,
    /// What it is.
    pub wear: Wear,
}

impl Outfit {
    /// Returns what the robot that carries `pack` wears.
    pub fn of(pack: &Pack) -> Self {
        let worn = |slot| {
            pack.equipped_armor(slot).map(|piece| Plating {
                mineral: piece.mineral,
                shielded: piece.shielded,
            })
        };
        Self {
            armor: ArmorSlot::ALL.map(worn),
            bag: pack.backpack,
        }
    }

    /// Returns the outfit as bytes: for each armor slot 0 when bare, else the rank of the mineral
    /// plus one with [`SHIELDED`] set on a shielded piece, then 0 or the rank of the backpack plus one.
    pub fn bytes(&self) -> [u8; OUTFIT_BYTES] {
        let plate = |worn: Option<Plating>| {
            worn.map_or(0, |p| {
                (p.mineral as u8 + 1) | if p.shielded { SHIELDED } else { 0 }
            })
        };
        let [head, chest, legs, boots] = self.armor.map(plate);
        let bag = self.bag.map_or(0, |bag| bag as u8 + 1);
        [head, chest, legs, boots, bag]
    }

    /// Returns the outfit [`Outfit::bytes`] wrote. A byte that names no mineral or no backpack
    /// reads as bare.
    pub fn from_bytes(bytes: [u8; OUTFIT_BYTES]) -> Self {
        let plate = |byte: u8| {
            let rank = usize::from(byte & !SHIELDED).checked_sub(1)?;
            Some(Plating {
                mineral: *Mineral::ALL.get(rank)?,
                shielded: byte & SHIELDED != 0,
            })
        };
        let [head, chest, legs, boots, bag] = bytes;
        let rank = usize::from(bag).checked_sub(1);
        Self {
            armor: [head, chest, legs, boots].map(plate),
            bag: rank.and_then(|rank| Bag::ALL.get(rank).copied()),
        }
    }

    /// Returns every piece of the outfit: what it is, the segment it hangs on, and its triangles
    /// in the frame of that segment.
    pub fn pieces(&self) -> Vec<(Wear, Seg, Soup)> {
        let mut all = Vec::new();
        for (slot, worn) in ArmorSlot::ALL.into_iter().zip(self.armor) {
            let Some(worn) = worn else {
                continue;
            };
            let tones = Tones::of(STONE_TONES[worn.mineral as usize], worn.shielded);
            let parts = armor(slot, &tones).into_iter();
            all.extend(parts.map(|(seg, soup)| (Wear::Armor(slot), seg, soup)));
        }
        all.extend(self.bag.map(|worn| (Wear::Bag, Seg::Torso, bag(worn))));
        all
    }
}

/// Returns whether the body of this machine may wear something new: the pack changed, or a body
/// was just spawned.
pub fn donned(pack: Option<Res<Pack>>, fresh: Query<(), Added<Outfit>>) -> bool {
    pack.is_some_and(|pack| pack.is_changed() || !fresh.is_empty())
}

/// Dresses the body of the player at this machine in what its pack says it wears.
pub fn don(pack: Res<Pack>, own: Own, mut bodies: Query<&mut Outfit>) {
    let Some((_, body)) = own.body() else {
        return;
    };
    if let Ok(mut outfit) = bodies.get_mut(body) {
        outfit.set_if_neq(Outfit::of(&pack));
    }
}

/// Hangs the pieces of every outfit that changed on the segments of its body, in place of the
/// ones it wore. They wear the shell material, which shows the colour of each triangle.
pub fn fit(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    looks: Res<Looks>,
    bodies: Query<(Entity, &Outfit, &Skeleton), Changed<Outfit>>,
    worn: Query<(Entity, &Piece)>,
) {
    for (body, outfit, skeleton) in &bodies {
        for (entity, _) in worn.iter().filter(|(_, piece)| piece.body == body) {
            commands.entity(entity).try_despawn();
        }
        for (wear, seg, soup) in outfit.pieces() {
            let look = (
                Mesh3d(meshes.add(soup.into_mesh())),
                MeshMaterial3d(looks.shell.clone()),
            );
            let piece = (Piece { body, wear }, look, Transform::IDENTITY);
            let on = ChildOf(skeleton.0[seg as usize]);
            commands.spawn((piece, Visibility::default(), on));
        }
    }
}

/// Hides the backpack of a body seated in a ship, where the backrest of the seat is, and shows
/// it anywhere else.
pub fn stow(bodies: Query<&AvatarPose>, mut bags: Query<(&Piece, &mut Visibility)>) {
    for (piece, mut visibility) in &mut bags {
        if piece.wear != Wear::Bag {
            continue;
        }
        let seated = bodies
            .get(piece.body)
            .is_ok_and(|pose| pose.mode == Mode::Seated);
        visibility.set_if_neq(if seated {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
