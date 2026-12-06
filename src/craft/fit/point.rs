//! The mount points of the hull: where each is, what kind it is, and how much it carries.

use abstractions_net::chest::HOLD_MOUNTS;

use super::tune::{FIXED_BEARS, TURRET_BEARS};

/// The kind of a mount point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mount {
    /// Bolted to the frame: sturdy, and what it carries points where the nose points.
    Fixed,
    /// A ring that turns: what it carries aims anywhere, but it bears less.
    Turret,
}

impl Mount {
    /// Returns the most mass in kilograms a mount of this kind carries.
    pub fn bears(self) -> f32 {
        match self {
            Mount::Fixed => FIXED_BEARS,
            Mount::Turret => TURRET_BEARS,
        }
    }

    /// Returns the plain name of the kind.
    pub fn name(self) -> &'static str {
        match self {
            Mount::Fixed => "fixed mount",
            Mount::Turret => "turret",
        }
    }
}

/// One mount point of the hull.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Where it is on the hull, as the hold screen names it.
    pub name: &'static str,
    /// Its kind.
    pub mount: Mount,
}

/// The mount points of the hull, in the order of the mount slots of the hold: four fixed mounts
/// on the frame, then two turrets on the back and the tail.
pub const POINTS: [Point; HOLD_MOUNTS] = [
    Point {
        name: "Nose",
        mount: Mount::Fixed,
    },
    Point {
        name: "Belly",
        mount: Mount::Fixed,
    },
    Point {
        name: "Port",
        mount: Mount::Fixed,
    },
    Point {
        name: "Starboard",
        mount: Mount::Fixed,
    },
    Point {
        name: "Dorsal",
        mount: Mount::Turret,
    },
    Point {
        name: "Tail",
        mount: Mount::Turret,
    },
];
