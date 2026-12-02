//! Ranged poses: where the hands hold a gun or a bow at the hip, at the aim, through a reload and
//! through a draw, and the strike layer that puts them there.
//!
//! Hip fire keeps the weapon low and ahead so the body can move; the aim brings the stock to the
//! cheek or the arms straight to the eye line; a reload drops the weapon to the chest while the free
//! hand goes to the belt and back; a bow is held out by the left hand while the right draws the
//! string to the cheek. Every point is in the frame of the torso, +X right, +Y up, -Z ahead, and
//! inside the reach of its arm.

use bevy::prelude::*;

use super::super::ik::reach;
use super::super::layer::Layer;
use super::Family;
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
        [Vec3::new(0.12, 0.1, -0.22), Vec3::new(0.04, 0.14, -0.36)],
        [Vec3::new(0.1, 0.3, -0.18), Vec3::new(0.03, 0.31, -0.42)],
    ],
    [
        [Vec3::new(0.14, 0.2, -0.16), Vec3::new(0.08, 0.24, -0.34)],
        [Vec3::new(0.14, 0.36, -0.1), Vec3::new(0.1, 0.38, -0.3)],
    ],
    [
        [Vec3::new(0.0, 0.1, -0.34), Vec3::new(-0.08, 0.14, -0.4)],
        [Vec3::new(0.05, 0.4, -0.08), Vec3::new(-0.08, 0.32, -0.46)],
    ],
];

/// Where the right hand lowers the weapon to for a reload, and where the left goes on the belt.
const RELOAD: [Vec3; 2] = [Vec3::new(0.12, 0.06, -0.24), Vec3::new(-0.15, 0.0, -0.1)];

/// How far back the kick of a shot moves both hands at its strongest, in metres.
const KICK: f32 = 0.04;

impl Family {
    /// Returns the family of a gun chassis.
    pub fn of_gun(kind: GunKind) -> Family {
        match kind {
            GunKind::FlintlockPistol => Family::Sidearm,
            GunKind::MineralRifle => Family::Rifle,
        }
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

/// Returns `k` eased in and out, from 0 to 1.
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Returns where the right and the left hand hold a weapon of `hold` doing `ranged`: between the
/// hip and the aim, dropped through a reload with the free hand to the belt and back, pushed back
/// by the kick, and turned up or down with the look, more so at the aim.
pub fn hands(hold: Hold, ranged: &Ranged) -> [Vec3; 2] {
    let [hip, aimed] = KEYS[hold as usize];
    let k = smooth(ranged.aim);
    let mut at = [hip[0].lerp(aimed[0], k), hip[1].lerp(aimed[1], k)];
    let r = ranged.reload.clamp(0.0, 1.0);
    if r > 0.0 && hold != Hold::Bow {
        let lowered = smooth(4.0 * r) * smooth(4.0 * (1.0 - r));
        at[0] = at[0].lerp(RELOAD[0], lowered);
        at[1] = at[1].lerp(RELOAD[1], (std::f32::consts::PI * r).sin());
    }
    let back = Vec3::Z * KICK * ranged.recoil.clamp(0.0, 1.0);
    let turn = Quat::from_rotation_x(ranged.pitch * (0.3 + 0.7 * k));
    at.map(|hand| PIVOT + turn * (hand + back - PIVOT))
}

/// Returns the strike layer that holds a weapon of `family` doing `ranged`, laid at `weight`: both
/// arms reach for their hands, the chest leans back a little with the kick.
pub fn layer(family: Family, ranged: &Ranged, weight: f32) -> Layer {
    let [right, left] = hands(family.hold(), ranged);
    let axis = match family.hold() {
        Hold::One => Quat::from_rotation_x(ranged.pitch) * Vec3::NEG_Z,
        Hold::Bow => Vec3::Y,
        _ => (left - right).normalize_or(Vec3::NEG_Z),
    };
    Layer {
        weight,
        trunk: [0.0, -0.08 * ranged.recoil.clamp(0.0, 1.0)],
        arms: [Some(reach(left, 0)), Some(reach(right, 1))],
        axis,
        engage: ranged.aim,
        ..default()
    }
}
