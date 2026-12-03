//! The parts of the guns: their paints and, for each gun, its boxes, bevelled bars and prisms in
//! metres, the gun pointing along -Z with its grip near the origin. A receiver, a stock and a fore
//! end are bars with bevelled edges; a barrel ends in a crown at the muzzle; a trigger sits in an
//! open guard under the action, a grip slants back, and sights stand on top. Wood, dark iron, brass
//! and the barrel's metal stay apart in tone so each part reads at a distance.

mod hand;
mod heavy;
mod long;

pub(super) use hand::{BOW, PISTOL};
pub(super) use heavy::{BEAM, CARBINE, LAUNCHER};
pub(super) use long::{RIFLE, SHOTGUN};

use super::mesh::Paint;

/// Wood of stocks, grips and bow limbs.
const WOOD: Paint = Paint::Fixed([0.22, 0.11, 0.05]);

/// Brass of fittings and coils.
const BRASS: Paint = Paint::Fixed([0.68, 0.50, 0.14]);

/// Dark iron parts.
const IRON: Paint = Paint::Fixed([0.18, 0.19, 0.22]);

/// The dark frame under the plates.
const FRAME: Paint = Paint::Fixed([0.10, 0.10, 0.12]);

/// The light armour plates and the bow string.
const PLATE: Paint = Paint::Fixed([0.74, 0.70, 0.62]);

/// The one warm accent.
const ACCENT: Paint = Paint::Fixed([0.85, 0.42, 0.10]);

/// The warmer wood of the rifle.
const RIFLE_WOOD: Paint = Paint::Fixed([0.26, 0.13, 0.06]);

/// The brighter brass of the rifle.
const RIFLE_BRASS: Paint = Paint::Fixed([0.72, 0.54, 0.16]);

/// The crystal of the rifle's sight.
const SIGHT: Paint = Paint::Fixed([0.40, 0.85, 1.00]);

/// The barrel's metal.
const METAL: Paint = Paint::Own(0);
