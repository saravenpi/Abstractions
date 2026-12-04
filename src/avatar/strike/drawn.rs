//! The model of a tool: the design of its figure, with the skin of its head, as long as its reach.
//! The hand, the ground and the pack draw this one model.

use bevy::prelude::*;

use crate::craft::build::{Build, Figure, Form, Intent};
use crate::craft::matter::Mineral;
use crate::craft::model::{Fit, Skin, Tri, set, tools};

/// Returns the tool figure of `build`, from the intent its head and counterweight serve, with the
/// thresholds of [`Figure::of`] that the icons use.
pub fn figure(build: &Build) -> Figure {
    let intent = match build.head.form {
        Form::Edge => Intent::Cut,
        Form::Mass => Intent::Crush,
        Form::Point if build.counterweight.is_some() => Intent::Throw,
        Form::Point => Intent::Pierce,
    };
    Figure::of(intent, build)
}

/// Returns the skin of the head of `build`: that of the stone whose numbers its head has, or bone
/// for a head of no stone.
fn head(build: &Build) -> Skin {
    let stone = Mineral::ALL
        .into_iter()
        .find(|stone| stone.material() == build.head.material);
    tools::head(stone)
}

/// Returns the triangles of the tool of `build`, the hand at the origin and the shaft along +Y,
/// moved `shift` metres along it: the design of its figure with the skin of its head, stretched so
/// that its tip is at its reach.
pub fn model(build: &Build, shift: f32) -> Vec<Tri> {
    let mut tris = tools::tool(figure(build), head(build), Some(build.reach()));
    set(&mut tris, &Fit::sized(Vec3::ONE, Vec3::Y * shift));
    tris
}
