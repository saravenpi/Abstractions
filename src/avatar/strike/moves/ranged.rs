//! Ranged poses: where the hands hold a gun or a bow at the hip, at the aim, through a reload and
//! through a draw, and the strike layer that puts them there.
//!
//! Hip fire keeps the weapon low and ahead so the body can move; the aim brings the stock to the
//! cheek or the arms straight to the eye line; a reload brings the weapon to the chest, its muzzle
//! up, while the free hand fetches a load from the belt, seats it in the magazine well or the breech
//! under the right hand and goes back to its hold; a bow is held out by the left hand while the right draws the
//! string to the cheek. Every point is in the frame of the torso, +X right, +Y up, -Z ahead, and
//! inside the reach of its arm. The arms of the robot cannot cross low in front of the chest, so a
//! long gun is held at the chest, canted across it, and the chest turns right by the cant: the
//! barrel then lies along the look, as a shooter blades the body behind a rifle.

use bevy::prelude::*;

use super::super::ik::reach;
use super::super::layer::Layer;
use super::Family;
use super::beats::{BEATS, arc, brought, seating, smooth};
use crate::craft::gun::GunKind;

/// Where the shoulders turn the aim up and down, in the frame of the torso.
const PIVOT: Vec3 = Vec3::new(0.0, 0.33, 0.0);

/// How a family holds its weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    /// In the right hand, the left joining it at the aim.
    One,
    /// Stock in the right hand, fore end in the left.
    Two,
    /// On the right shoulder, steadied by the left.
    Shoulder,
    /// Bow in the left hand, string in the right.
    Bow,
}

/// What a ranged weapon is doing this frame, each share from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ranged {
    /// From the hip to the full aim.
    pub aim: f32,
    /// How far a reload has gone, 0 when none is under way.
    pub reload: f32,
    /// How far the kick of the last shot still pushes the weapon back.
    pub recoil: f32,
    /// Pitch of the look relative to the trunk, positive up, in radians.
    pub pitch: f32,
}

/// The right hand then the left hand of each hold, at the hip and at the aim.
const KEYS: [[[Vec3; 2]; 2]; 4] = [
    [
        [Vec3::new(0.2, 0.1, -0.38), Vec3::new(-0.12, 0.08, -0.16)],
        [Vec3::new(0.05, 0.3, -0.42), Vec3::new(0.03, 0.28, -0.4)],
    ],
    [
        [Vec3::new(0.22, 0.28, -0.16), Vec3::new(0.16, 0.28, -0.3)],
        [Vec3::new(0.12, 0.4, -0.16), Vec3::new(0.12, 0.4, -0.34)],
    ],
    [
        [Vec3::new(0.22, 0.28, -0.16), Vec3::new(0.16, 0.28, -0.3)],
        [Vec3::new(0.1, 0.42, -0.14), Vec3::new(0.1, 0.42, -0.3)],
    ],
    [
        [Vec3::new(0.0, 0.1, -0.34), Vec3::new(-0.08, 0.14, -0.4)],
        [Vec3::new(0.05, 0.4, -0.08), Vec3::new(-0.08, 0.32, -0.46)],
    ],
];

/// Where the right hand brings the weapon to for a reload, well out before the right of the chest so
/// neither elbow flares, and where the left takes a load from the belt.
const RELOAD: [Vec3; 2] = [Vec3::new(0.12, 0.18, -0.32), Vec3::new(-0.15, 0.0, -0.1)];

/// Where the magazine well or the breech lies from the right hand while the weapon is brought in
/// for a reload: above it and to its left, near the middle of the chest, where the left hand seats
/// the load.
const WELL: Vec3 = Vec3::new(-0.1, 0.08, -0.04);

/// How far the weapon is shoved down as the load seats, and lifted just before, in metres.
const SEAT_DROP: f32 = 0.04;

/// How far out before the straight line the free hand swings from the belt to the well, in metres.
const ARC: f32 = 0.06;

/// How far the muzzle tips up while the weapon is brought in for a reload, in radians.
const RELOAD_TILT: f32 = 0.6;

/// How far back the kick of a shot moves both hands at its strongest, in metres.
const KICK: f32 = 0.04;

impl Family {
    /// Returns the family of a gun chassis, as the catalogue of guns names it.
    pub fn of_gun(kind: GunKind) -> Family {
        Family::of_id(u16::from(kind.family())).unwrap_or(Family::Rifle)
    }

    /// Returns how a ranged family holds its weapon.
    pub fn hold(self) -> Hold {
        match self {
            Family::Sidearm => Hold::One,
            Family::Launcher => Hold::Shoulder,
            Family::Bow => Hold::Bow,
            _ => Hold::Two,
        }
    }
}

/// Returns where the right and the left hand hold a weapon of `hold` raised `aim` of the way from
/// the hip to the aim, before the look turns them.
fn held(hold: Hold, aim: f32) -> [Vec3; 2] {
    let [hip, aimed] = KEYS[hold as usize];
    let k = smooth(aim);
    [hip[0].lerp(aimed[0], k), hip[1].lerp(aimed[1], k)]
}

/// Returns how far a long gun held by `hold` with the hands at `right` and `left` points to the
/// left of straight ahead of the chest, in radians: the chest turns right as far. A one-handed gun
/// and a bow are not canted.
pub fn cant(hold: Hold, [right, left]: [Vec3; 2]) -> f32 {
    let way = left - right;
    match hold {
        Hold::Two | Hold::Shoulder => (-way.x).atan2(-way.z),
        Hold::One | Hold::Bow => 0.0,
    }
}

/// Returns where the right and the left hand hold a weapon of `hold` at `at` when the reload is `r`
/// of the way through, and how far the weapon is brought in, 0 to 1: the right hand brings it to
/// the chest, the left goes to the belt, swings out and up to the well under the right hand, rests there
/// while the load seats with a lift and a shove down, and goes back to its hold. A bow has no reload.
fn reloading(hold: Hold, r: f32, at: [Vec3; 2]) -> ([Vec3; 2], f32) {
    if r <= 0.0 || hold == Hold::Bow {
        return (at, 0.0);
    }
    let lowered = brought(r);
    let right = at[0].lerp(RELOAD[0], lowered) - Vec3::Y * SEAT_DROP * seating(r);
    let [belt, well, gone] = BEATS;
    let off = at[1]
        .lerp(RELOAD[1], smooth(r / belt))
        .lerp(right + WELL, smooth((r - belt) / (well - belt)))
        .lerp(at[1], smooth((r - gone) / (1.0 - gone)))
        + Vec3::NEG_Z * ARC * arc(r);
    ([right, off], lowered)
}

/// Returns where the right and the left hand hold a weapon of `hold` doing `ranged`: between the
/// hip and the aim, brought in through a reload while the free hand fetches and seats a load,
/// pushed back by the kick along the weapon, and turned up or down with the look about the level
/// axis across the weapon, nearly as far at the hip as at the aim.
pub fn hands(hold: Hold, ranged: &Ranged) -> [Vec3; 2] {
    let rest = held(hold, ranged.aim);
    let across = Quat::from_rotation_y(cant(hold, rest));
    let (at, _) = reloading(hold, ranged.reload.clamp(0.0, 1.0), rest);
    let back = across * Vec3::Z * KICK * ranged.recoil.clamp(0.0, 1.0);
    let k = smooth(ranged.aim);
    let turn = Quat::from_axis_angle(across * Vec3::X, ranged.pitch * (0.7 + 0.3 * k));
    at.map(|hand| PIVOT + turn * (hand + back - PIVOT))
}

/// Returns the strike layer that holds a weapon of `family` doing `ranged`, laid at `weight`: both
/// arms reach for their hands, the weapon lies along its hold and tips its muzzle up through a
/// reload, and the chest turns right by the cant of a long gun and leans back a little with the
/// kick.
pub fn layer(family: Family, ranged: &Ranged, weight: f32) -> Layer {
    let hold = family.hold();
    let [right, left] = hands(hold, ranged);
    let rest = held(hold, ranged.aim);
    let turn = -cant(hold, rest);
    let tip = RELOAD_TILT * reloading(hold, ranged.reload.clamp(0.0, 1.0), rest).1;
    let still = Ranged {
        reload: 0.0,
        ..*ranged
    };
    let [aim_right, aim_left] = hands(hold, &still);
    let up = Quat::from_axis_angle(Quat::from_rotation_y(-turn) * Vec3::X, tip);
    let axis = match hold {
        Hold::One => Quat::from_rotation_x(ranged.pitch + tip) * Vec3::NEG_Z,
        Hold::Bow => Vec3::Y,
        _ => up * (aim_left - aim_right).normalize_or(Vec3::NEG_Z),
    };
    Layer {
        weight,
        trunk: [turn, -0.08 * ranged.recoil.clamp(0.0, 1.0)],
        arms: [Some(reach(left, 0)), Some(reach(right, 1))],
        axis,
        engage: ranged.aim,
        ..default()
    }
}
