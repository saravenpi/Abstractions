//! Breaking stones: the left mouse button held has the robot strike the rock under the crosshair,
//! within its reach, blow after blow. Each blow cracks the rock, and the blow that breaks it takes a
//! piece off. The stone is the one the rock looks like: a basalt column gives basalt, a flint nodule
//! flint. A piece is at most [`HANDFUL`] kilograms, laid on the ground as a heap for the robot to
//! walk over; the rock keeps the rest, shrinks as it is quarried and is gone when its mass is used
//! up.

mod aim;
pub mod bite;
pub mod burn;
pub(crate) mod chop;
pub(crate) mod crack;
pub(crate) mod debris;
pub(crate) mod dig;
pub(crate) mod hold;
pub mod hollow;
pub(crate) mod jolt;
pub mod limit;
pub mod mode;
pub mod power;
pub(crate) mod split;
pub(crate) mod stance;
pub mod strike;
pub mod tier;
pub mod tune;
mod tunnel;

#[cfg(test)]
mod tests_bite;
#[cfg(test)]
mod tests_feel;
#[cfg(test)]
mod tests_power;
#[cfg(test)]
mod tests_strike;

use bevy::prelude::*;

use self::crack::outer_of;
use super::Stack;
use super::tune::{FIST_JOULES, FIST_MASS, FIST_STIFFNESS, HANDFUL, PIECE_SPEED};
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::{Place, swing};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::wield::Held;
use crate::effects::Fling;
use crate::world::rocks::{Rock, RockId, Taken};
use crate::world::trees::Tree;

/// Non-rock harvest target for the knap swing animation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HarvestTarget {
    /// Standing choppable tree.
    Tree(Tree),
    /// Terrain surface to dig into an underground vein: the blow that breaks the face.
    Ground,
    /// A face of the ground struck: it cracks, and breaks into a [`HarvestTarget::Ground`] dig once
    /// it has taken its blows.
    Face,
    /// A placed chest, torch or workbench, by its id: the blow breaks it.
    Prop(u64),
}

/// Request to swing at a tree or ground patch under the crosshair.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Forage {
    /// Whether chopping a tree or digging terrain.
    pub target: HarvestTarget,
    /// Hit point in render space.
    pub at: Vec3,
}

/// Emitted when the [`Forage`] swing lands on target.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Foraged {
    /// Whether chopping a tree or digging terrain.
    pub target: HarvestTarget,
    /// Hit point in render space.
    pub at: Vec3,
}

/// The robot asks to strike `rock` at `at`, a point in render space, to break a piece off it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Knock {
    /// The rock to strike.
    pub rock: Rock,
    /// Where the crosshair meets it, in render space.
    pub at: Vec3,
}

/// The blow a [`Knock`] asked for reached the rock: the piece comes away now.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Knocked {
    /// The rock struck.
    pub rock: Rock,
    /// Where the blow reached it, in render space.
    pub at: Vec3,
}

/// A blow that landed on stone or on the face of the ground and was judged: it cracked what it
/// struck, or broke it. The hit-stop, the kick of the camera, the voice, the sparks and the debris
/// follow it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Hewn {
    /// Where the blow landed, in render space.
    pub at: Vec3,
    /// The stone struck, or the one under the face of the ground.
    pub mineral: Mineral,
    /// What the blow met: soil, stone or crystal.
    pub outer: Outer,
    /// True when the blow broke a piece off or dug the face.
    pub broke: bool,
}

/// Registers the cracks of what is struck, the work on the pits and the modes of a dig.
pub(crate) fn picking(app: &mut App) {
    crack::plugin(app);
    hollow::plugin(app);
    power::plugin(app);
    mode::plugin(app);
}

/// Returns the stone the rock `rock` gives: the ore of a cave node, the one its look shows, or nothing
/// for a rock that gives no stone to knap.
pub fn stone_of(rock: &Rock) -> Option<Mineral> {
    rock.stone()
}

/// Breaks a piece off `rock` scaled by `scale`, at most a handful and what the rock has left of the
/// most it gives ([`Rock::most`]), and notes the mass removed: the piece is the stack of its stone
/// that the ground lays as a heap. A piece that would leave less than a unit of stone takes the rest.
pub(super) fn quarry(rock: Option<Rock>, scale: f32, taken: &mut Taken) -> Option<(RockId, Stack)> {
    let rock = rock?;
    let stone = stone_of(&rock)?;
    let material = stone.material();
    let whole = taken
        .whole(rock.id)
        .unwrap_or_else(|| rock.mass(material.density).min(rock.most()));
    let remaining = whole - taken.kilograms(rock.id);
    (remaining > 0.0).then_some(())?;
    let stuff = Stuff::Mineral(stone);
    let piece = (HANDFUL * scale).min(remaining);
    let mass = if remaining - piece < stuff.unit_mass() {
        remaining
    } else {
        piece
    };
    taken.quarry(rock.id, mass, whole);
    Some((
        rock.id,
        Stack {
            stuff,
            material,
            mass,
        },
    ))
}

/// Returns the ore a dig breaks loose: `volume` cubic metres of `mineral`, the heap the ground lays,
/// as heavy as that rock is.
pub fn ore(mineral: Mineral, volume: f32) -> Stack {
    let material = mineral.material();
    Stack {
        stuff: Stuff::Mineral(mineral),
        material,
        mass: volume.max(0.0) * material.density,
    }
}

/// Returns the head that struck a rock and the energy of its blow on a world of `place`: the head
/// of the held tool swung at full speed, or the robot's fist.
pub(super) fn striker(held: &Held, place: &Place) -> (Body, f32) {
    let fist = Body {
        stiffness: FIST_STIFFNESS,
        mass: FIST_MASS,
    };
    held.0.as_ref().map_or((fist, FIST_JOULES), |hold| {
        let head = Body {
            stiffness: hold.build.head.material.stiffness,
            mass: hold.build.head.mass,
        };
        (head, swing(&hold.build, place).energy)
    })
}

/// Returns the crack of `stone` struck by `tool` with `joules` where the blow `knocked` reached it.
pub(super) fn sound_of(stone: Mineral, knocked: &Knocked, (tool, joules): (Body, f32)) -> Impact {
    let material = stone.material();
    Impact {
        at: knocked.at,
        joules,
        cut: false,
        outer: outer_of(stone),
        struck: Body {
            stiffness: material.stiffness,
            mass: knocked.rock.mass(material.density),
        },
        tool,
        deflected: false,
    }
}

/// Returns the piece of `kilograms` of `stone` broken off where the blow `knocked` reached it,
/// flying off the rock along `up`: a sphere of its own mass, the very stone the robot picks up.
pub(super) fn piece(stone: Mineral, knocked: &Knocked, (kilograms, up): (f32, Vec3)) -> Fling {
    let volume = kilograms / stone.material().density;
    let radius = (3.0 * volume / (4.0 * std::f32::consts::PI)).cbrt();
    Fling {
        at: knocked.at,
        velocity: up * PIECE_SPEED,
        radius,
        colour: stone.linear(),
        wet: false,
        tag: None,
        ground: None,
    }
}

/// Returns five angular chips fanned outward around `up` when a piece breaks off `stone`.
pub(super) fn chips(stone: Mineral, knocked: &Knocked, (kilograms, up): (f32, Vec3)) -> [Fling; 5] {
    let volume = kilograms / stone.material().density;
    let base = (3.0 * volume / (4.0 * std::f32::consts::PI)).cbrt();
    let (u, v) = up.any_orthonormal_pair();
    let tone = stone.linear();
    std::array::from_fn(|k| {
        let angle = k as f32 * std::f32::consts::TAU / 5.0 + 0.35;
        let out = u * angle.cos() + v * angle.sin();
        let dir = (up * (0.9 + 0.15 * (k % 2) as f32) + out * 0.85).normalize_or(up);
        let shade = 0.82 + 0.1 * (k as f32);
        Fling {
            at: knocked.at,
            velocity: dir * PIECE_SPEED * (1.15 + 0.16 * k as f32),
            radius: base * (0.35 + 0.04 * (k % 4) as f32),
            colour: tone.map(|c| c * shade),
            wet: false,
            tag: None,
            ground: None,
        }
    })
}
