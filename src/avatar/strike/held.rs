//! The held tool: a craft recipe in the hand, with the numbers its build has on this world.

use bevy::prelude::*;

use super::act::Strike;
use super::layer::Layer;
use super::tune::{COAST, HEAVY_HEAD, LIGHT, PARRY, PARRY_LIGHT};
use crate::craft::arms::{Family, moveset_of};
use crate::craft::build::{
    Build, Figure, Form, Intent, Place, Recipe, Swing, Throw, edged, lives, mass, swing, throw,
};

/// How a build is swung, from its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    /// A point: stabbed straight ahead.
    Thrust,
    /// A heavy head: chopped or smashed, overhead unless swung sideways.
    Chop,
    /// An edge or a light head: slashed in the direction the mouse asks.
    Slash,
}

impl Style {
    /// Returns how `build` is swung: a head with more than [`HEAVY_HEAD`] of the mass chops, a
    /// pickaxe too, a lighter point thrusts, anything else slashes.
    pub fn of(build: &Build) -> Self {
        let share = build.head.mass / mass(&build.pieces()).max(f32::EPSILON);
        match build.head.form {
            _ if share > HEAVY_HEAD => Style::Chop,
            Form::Point => Style::Thrust,
            _ => Style::Slash,
        }
    }

    /// Returns the intent a blow of this style carries.
    pub fn intent(self) -> Intent {
        match self {
            Style::Thrust => Intent::Pierce,
            Style::Chop => Intent::Crush,
            Style::Slash => Intent::Cut,
        }
    }
}

/// The tool in the robot's hands, on the root of its body.
#[derive(Component, Debug, Clone, PartialEq)]
#[require(Strike, Layer)]
pub struct Held {
    /// The id of the item in the pack, which wear is counted on.
    pub id: u32,
    /// The item as it is stored.
    pub recipe: Recipe,
    /// The build the recipe makes.
    pub build: Build,
    /// The world it is used on.
    pub place: Place,
    /// How it swings there.
    pub swing: Swing,
    /// How it flies there.
    pub throw: Throw,
    /// How it is swung.
    pub style: Style,
    /// True while it is in the hands, false while it is stowed.
    pub out: bool,
    /// True when its edge or its point is worn out: every blow of it glances until it is dressed.
    /// A blunt head is never dull.
    pub dull: bool,
}

impl Held {
    /// Returns the item of `recipe`, built as `build`, in the hands at `place`, its edge dull when
    /// the blows counted on the recipe have reached its life.
    pub fn new(recipe: Recipe, build: Build, place: Place) -> Self {
        let swung = swing(&build, &place);
        Self {
            id: 0,
            dull: edged(&build) && recipe.wear.dull(&lives(&build, &swung)),
            swing: swung,
            throw: throw(&build, &place),
            style: Style::of(&build),
            recipe,
            build,
            place,
            out: true,
        }
    }

    /// Returns true when the item is made to be thrown: the right mouse button draws and throws
    /// it, a click stabs with it.
    pub fn thrown(&self) -> bool {
        self.recipe.design.intent == Intent::Throw
    }

    /// Returns how heavy the tool swings, 0 light to 1 of great inertia: a heavy one is swung from
    /// the legs, a light one from the arm.
    pub fn heft(&self) -> f32 {
        self.swing.inertia / (self.swing.inertia + COAST)
    }

    /// Returns how long a raised guard parries a blow, in seconds: shorter for a very light tool.
    pub fn parry(&self) -> f32 {
        match self.throw.mass < LIGHT {
            true => PARRY_LIGHT,
            false => PARRY,
        }
    }

    /// Returns the share of the mass of the counterweight among head and counterweight, 0 to 1: how
    /// much it calms the kickback of a blow.
    pub fn counter(&self) -> f32 {
        let weight = self.build.counterweight.map_or(0.0, |w| w.mass);
        weight / (weight + self.build.head.mass).max(f32::EPSILON)
    }

    /// Returns the animation family this tool plays, from the figure its build reads as: 1 knife,
    /// 2 sword, 3 greatsword, 4 spear, 5 axe, 6 hammer, see `crate::craft::arms::WEAPONS`.
    pub fn moveset(&self) -> u8 {
        let figure = Figure::of(self.recipe.design.intent, &self.build);
        moveset_of(Family::Hand(figure))
    }
}
