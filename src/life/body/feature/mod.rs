//! Anatomy past the bones: the listed features a body carries, the muscle and fat masses under its
//! hide with the joints and the feet of its legs, and the one focal feature a species is told by from
//! afar.
//!
//! Each skeletal archetype reads as two real donor animals (`donor`), which set its muscle masses and
//! the focal features it prefers. The causes of a species (`cause`) come first: the cold grows a mane,
//! a charger a horn set, a dangerous or ambushing reptile build a ridge down its back, an ambusher a
//! crest, an armoured build its plates. A back carries one dorsal feature: a sail, or a row of spines or
//! of plates. The focal feature grows
//! with the danger of the species, up to [`tune::GAIN`] more on the largest hunters and on bosses.

pub(super) mod back;
mod cause;
mod donor;
mod focal;
mod foot;
mod girdle;
mod grow;
mod masses;
mod ridge;
mod tune;

pub use cause::{Cause, cause};

use bevy::math::Vec3;

use self::cause::wanted;
use self::donor::donor;
use self::focal::crown;
use self::masses::masses;
use super::make::Make;
use super::skeletal::COUNT;
use crate::life::Plan;

/// A feature behaviour reads now and attacks will read later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureKind {
    /// Horns or tusks.
    Horn,
    /// A tail that can sweep.
    Tail,
    /// A long neck that can lunge.
    Neck,
    /// Jaws.
    Jaw,
    /// Armour plates.
    Plate,
    /// A gland.
    Gland,
    /// Spines.
    Spike,
    /// A crest or a frill on the head, which the animal can raise.
    Crest,
    /// A heavy club at the end of the tail.
    Club,
    /// A mane of long hair along the neck.
    Mane,
}

/// A listed feature with its size and tissue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feature {
    /// Which feature.
    pub kind: FeatureKind,
    /// Size in metres.
    pub size: f32,
    /// Index into the species' tissues.
    pub tissue: u8,
}

/// A muscle or fat mass under the hide: an ellipsoid in the frame of one part, at rest. A hide blends
/// it in; the far meshes leave it out, and nothing measures reach or contact by it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mass {
    /// Index of the part whose frame it sits in and whose bone it follows.
    pub part: u8,
    /// Centre in the frame of that part, metres.
    pub at: Vec3,
    /// Half axes along the X, Y and Z of that frame, metres.
    pub radii: Vec3,
    /// True for a foot: it stands on the ground under the last bone of a leg and may reach out of that
    /// bone forward and to the sides, where every other mass stays within its part.
    pub foot: bool,
}

/// The one feature a species is told by from afar.
#[derive(Debug, Clone, PartialEq)]
pub struct Focal {
    /// What it is.
    pub kind: FeatureKind,
    /// Indices of the parts that draw it, in part order.
    pub parts: Vec<u8>,
    /// How many times larger it is drawn than on a harmless animal of the same build: 1 to 1.5.
    pub scale: f32,
}

/// Returns how many parts a body of `form`, its plan and archetype, keeps free for its focal feature
/// while it is built: a vertebrate keeps [`tune::ROOM`], so its focal feature always has room. The
/// eight-legged strider and the crawler need every part for their legs, eyes and jaws.
pub fn room((plan, archetype): (Plan, u8)) -> usize {
    match plan == Plan::Skeletal && archetype % COUNT <= tune::VERTEBRATES {
        true => tune::ROOM,
        false => 0,
    }
}

/// Lays the armour of an armoured build on the body in `m`: a row of low graded plates along the
/// midline of its back, if it has a free back and room.
pub fn armour(m: &mut Make) {
    ridge::plates(m, tune::ARMOUR);
}

/// Roots what the body in `m` carries on its back on its back line, then gives it, of `form`, its focal
/// feature by `cause` and, on a skeleton, the muscle masses of its donor animals. A body of another
/// plan grows nothing: its focal feature is the most telling feature it already has.
pub fn anatomy(m: &mut Make, (plan, archetype): (Plan, u8), cause: Cause) {
    back::settle(m);
    let skeletal = plan == Plan::Skeletal;
    let donor = donor(archetype % COUNT, m.t.wing.is_some());
    let wants = match skeletal {
        true => wanted(archetype % COUNT, m.guild, cause, &donor),
        false => Vec::new(),
    };
    crown(m, &wants, cause.danger);
    if skeletal {
        m.kit.body.masses = masses(&m.kit.body, &donor, cause.sag);
    }
}
