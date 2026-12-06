//! What a blow of mining sounds as, decided on the game side: the matter by the class of the
//! mineral, the recipe by the tool and by whether the blow broke, the level by the tier of the pick,
//! a creak by the stage of the crack, and the size by where the blow landed and the mode of the dig.

use super::super::kind::{Kind, Matter};
use super::super::strike::Strike;
use super::tune::{
    BREAK_LEVEL, CREAK_LEVEL, CREAK_SIZE, DEBRIS_LEVEL, HAND_LEVEL, HARD_ORE, NODE_SIZE,
    ORE_DENSITY, PICK_LEVEL, PICKUP_KG, PICKUP_LEVEL, SHAPED_SIZE,
};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::craft::pack::Hewn;
use crate::craft::pack::crack::outer_of;
use crate::craft::pack::mode::DigMode;

/// What a blow is struck with and into, as its sound needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stroke {
    /// Tier of the pick: 0 for bare hands or a tool that does not strike rock.
    pub tier: u8,
    /// True for bare hands.
    pub hands: bool,
    /// Stage the crack reached with this blow, 0 to 3.
    pub stage: u8,
    /// The mode of the dig, for a blow on the face of the ground; freeform for a rock.
    pub dig: DigMode,
    /// True for a mineral node of a cave, or a crystal that carries its own ore.
    pub node: bool,
}

/// Returns the matter `mineral` rings as: a clear crystal or a glass as crystal, a stone lighter
/// than [`ORE_DENSITY`] as stone, and a denser one as an ore, hard from [`HARD_ORE`] up.
pub fn class(mineral: Mineral) -> Matter {
    let m = mineral.material();
    match outer_of(mineral) {
        Outer::Crystal => Matter::Crystal,
        _ if m.density < ORE_DENSITY => Matter::Stone,
        _ if m.hardness < HARD_ORE => Matter::SoftOre,
        _ => Matter::HardOre,
    }
}

/// Returns the matter the blow `hewn` met: soil, or the class of its stone.
pub fn matter(hewn: &Hewn) -> Matter {
    match hewn.outer {
        Outer::Soil => Matter::Soil,
        _ => class(hewn.mineral),
    }
}

/// Returns how loud a blow of `stroke` is: bare hands softly, a pick louder with each tier.
pub fn level(stroke: &Stroke) -> f32 {
    match stroke.hands {
        true => HAND_LEVEL,
        false => (PICK_LEVEL.0 + PICK_LEVEL.1 * f32::from(stroke.tier.min(5))).min(1.0),
    }
}

/// Returns the creak of a crack in `matter` at `stage` under a blow at `level`, or nothing before
/// the crack begins: each later stage sounds smaller, so higher, and louder.
fn creak(matter: Matter, level: f32, stage: u8) -> Option<Strike> {
    (stage > 0).then(|| {
        let later = f32::from(stage.min(3) - 1);
        let loud = level * (CREAK_LEVEL.0 + CREAK_LEVEL.1 * later);
        Strike {
            size: CREAK_SIZE.0 / (1.0 + CREAK_SIZE.1 * later),
            ..Strike::of(Kind::Creak, matter, loud)
        }
    })
}

/// Returns the break of `matter` under a blow at `level` in the dig mode `dig`, of a body of `size`
/// in a freeform dig: the split, then the debris that settles. A block or a level dig breaks more
/// ground, so lower and longer.
fn broken(matter: Matter, level: f32, (dig, size): (DigMode, f32)) -> [Option<Strike>; 2] {
    let size = match dig {
        DigMode::Free => size,
        DigMode::Block => SHAPED_SIZE.0,
        DigMode::Level => SHAPED_SIZE.1,
    };
    let split = Strike {
        size,
        ..Strike::of(Kind::Split, matter, (level * BREAK_LEVEL).min(1.0))
    };
    let debris = Strike {
        size,
        ..Strike::of(Kind::Debris, matter, level * DEBRIS_LEVEL)
    };
    [Some(split), Some(debris)]
}

/// Returns the sounds of the blow `hewn` struck as `stroke` says: the break and its debris when it
/// broke; else the blow itself, bare hands scooping, a pick digging soil or chipping stone, ore and
/// crystal, and the creak of the crack it grew.
pub fn hew(hewn: &Hewn, stroke: &Stroke) -> [Option<Strike>; 2] {
    let (matter, level) = (matter(hewn), level(stroke));
    let size = if stroke.node { NODE_SIZE } else { 1.0 };
    if hewn.broke {
        return broken(matter, level, (stroke.dig, size));
    }
    let kind = match (stroke.hands, matter) {
        (true, _) => Kind::Scoop,
        (false, Matter::Soil) => Kind::Dig,
        _ => Kind::Chip,
    };
    let blow = Strike {
        size,
        ..Strike::of(kind, matter, level)
    };
    [Some(blow), creak(matter, level, stroke.stage)]
}

/// Returns the clank of a blow of `stroke` on `matter` that was refused.
pub fn refused(matter: Matter, stroke: &Stroke) -> Strike {
    Strike::of(Kind::Clank, matter, level(stroke))
}

/// Returns the tick of a piece taken into the pack when the pack `gained` that many kilograms, or
/// nothing when the gain is no piece: too small, too large, or a loss.
pub fn pickup(gained: f32) -> Option<Strike> {
    let piece = (PICKUP_KG.0..=PICKUP_KG.1).contains(&gained);
    piece.then(|| Strike::of(Kind::Pickup, Matter::Stone, PICKUP_LEVEL))
}
