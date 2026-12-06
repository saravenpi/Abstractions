//! The lay of a hide: where each of its points sits in the pattern of its covering.
//!
//! A hide is skinned, so a pattern drawn from where a point is now would slide over the animal as
//! it moves. The pattern is drawn from where the point was grown instead, at rest, counted in
//! features: locks of fur, scales or folds. Each part maps its own piece of the body, stretched
//! along its bone and finer or coarser by its region, and starts where its parent left its socket,
//! so the pattern runs on across every joint. A point follows the maps of its parts by its weights.

use bevy::math::{Mat3, Vec3};

use super::tune::{
    CREASE_GAIN, CREASE_LOW, CREASE_SPAN, FEATURE, FEWEST, FINEST, FRINGE, GROWTH, PILE, PILE_MOST,
    REFERENCE,
};
use super::warp::{pile, warp};
use crate::life::body::fine::Cover;
use crate::life::body::hide::Hide;
use crate::life::body::{Body, frames};

/// How one part maps the body to the pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Chart {
    /// Where the pattern puts the origin of the part, in metres.
    placed: Vec3,
    /// The origin of the part in the body frame at rest.
    origin: Vec3,
    /// The stretch of the pattern around that origin.
    stretch: Mat3,
    /// Length of the fur of the part, as a share of the fur of the trunk.
    pile: f32,
}

/// The lay of the hide of one body in one covering.
#[derive(Debug, Clone, PartialEq)]
pub struct Lay {
    /// Metres of one feature on this body.
    pub feature: f32,
    /// Metres of the longest fur this body grows.
    pub longest: f32,
    /// The chart of each part, in part order.
    charts: Vec<Chart>,
}

/// Returns the metres of one feature on a body `length` metres long: [`FEATURE`] on a body of
/// [`REFERENCE`], growing slower than the body, and on a small body never under [`FINEST`] nor
/// over one [`FEWEST`]th of its length.
pub fn feature(length: f32) -> f32 {
    let grown = FEATURE * (length.max(0.0) / REFERENCE).powf(GROWTH);
    grown.max(FINEST.min(length / FEWEST))
}

/// Returns how much of a crease a point with `weights`, heaviest first, lies in, from 0 on one
/// part to 1 in the middle of a joint.
pub fn crease(weights: &[f32; 4]) -> f32 {
    ((1.0 - weights[0]) * CREASE_GAIN).clamp(0.0, 1.0)
}

/// Returns the number a point carries for the shader: the size of a feature in whole millimetres,
/// and in its fraction the `crease` from 0 to 1.
pub fn pack(feature: f32, crease: f32) -> f32 {
    (feature * 1000.0).round().max(1.0) + CREASE_LOW + CREASE_SPAN * crease.clamp(0.0, 1.0)
}

impl Lay {
    /// Returns the lay of the hide of `body` in `cover`. Parts come parents first, so each chart
    /// starts where the chart of its parent puts its socket.
    pub fn of(body: &Body, cover: Cover) -> Self {
        let mut charts: Vec<Chart> = Vec::with_capacity(body.parts.len());
        for (part, (origin, turn)) in body.parts.iter().zip(frames(&body.parts)) {
            let bone = match part.shape.hangs() {
                true => turn * Vec3::NEG_Y,
                false => turn * Vec3::Z,
            };
            let (run, fine) = warp(cover, part.kind);
            let along = Mat3::from_cols(bone * bone.x, bone * bone.y, bone * bone.z);
            let stretch = (Mat3::IDENTITY + along * (1.0 / run.max(1e-3) - 1.0)) * fine;
            let parent = part.parent.and_then(|p| charts.get(usize::from(p)));
            let placed = parent.map_or(origin, |c| c.placed + c.stretch * (origin - c.origin));
            charts.push(Chart {
                placed,
                origin,
                stretch,
                pile: pile(part.kind),
            });
        }
        Self {
            feature: feature(body.length),
            longest: PILE_MOST.0.min(PILE_MOST.1 * body.length),
            charts,
        }
    }

    /// Returns where the point at `at` at rest, following `joints` by `weights`, sits in the
    /// pattern, in features.
    pub fn at(&self, at: Vec3, joints: &[u16; 4], weights: &[f32; 4]) -> Vec3 {
        let own = joints.iter().zip(weights);
        let metres = own.fold(Vec3::ZERO, |sum, (&joint, &weight)| {
            let chart = self.charts.get(usize::from(joint));
            sum + chart.map_or(at, |c| c.placed + c.stretch * (at - c.origin)) * weight
        });
        metres / self.feature
    }

    /// Returns the two coordinate sets of the points of `hide`: the place in the pattern across
    /// and up in the first, and in the second its place along with the number of [`pack`].
    pub fn coords(&self, hide: &Hide) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
        let points = hide.points.iter().zip(&hide.joints).zip(&hide.weights);
        let placed = points.map(|((&at, joints), weights)| {
            let place = self.at(at, joints, weights);
            let mark = pack(self.feature, crease(weights));
            ([place.x, place.y], [place.z, mark])
        });
        placed.unzip()
    }

    /// Returns the metres of fur on a point facing `normal` at rest that follows `joints` by
    /// `weights`: the length of its region, longer where the hide faces down, and never over the
    /// longest fur of the body.
    pub fn pile(&self, normal: Vec3, joints: &[u16; 4], weights: &[f32; 4]) -> f32 {
        let own = joints.iter().zip(weights);
        let share = own.fold(0.0, |sum, (&joint, &weight)| {
            sum + self.charts.get(usize::from(joint)).map_or(1.0, |c| c.pile) * weight
        });
        (self.feature * PILE * share * (1.0 + FRINGE * (-normal.y).max(0.0))).min(self.longest)
    }
}
