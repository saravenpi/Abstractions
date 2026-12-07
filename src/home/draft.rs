//! The draft of the base: what the pieces draw into, each in its own level frame on the lot.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::block::{Block, FLUSH};
use super::glow::{GLOWS, Glow};
use super::lot::Lot;
use super::rise::Floor;
use super::soup::Soup;
use super::tune::Spot;

/// Which mesh of the base a piece is drawn into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// The shell and everything outside: drawn from as far as the base is.
    Shell,
    /// The furniture of the rooms: drawn only near the habitat.
    Inside,
    /// The panes of the windows, which the eye sees through.
    Glass,
}

/// The base while it is drawn. Pieces draw in the frame set by [`Draft::stand`]; everything is
/// kept in the frame of the base.
pub struct Draft<'a> {
    /// The ground the base stands on.
    pub(super) lot: &'a Lot,
    /// Pose of the piece being drawn, in the frame of the base.
    pub(super) pose: Affine3A,
    /// The shell of the habitat and everything outside it, lit by the sun and the lamps.
    pub lit: Soup,
    /// The furniture of the rooms of the habitat.
    pub inside: Soup,
    /// The panes of the windows.
    pub glass: Soup,
    /// The glowing parts, one soup per [`Glow`].
    pub glows: [Soup; GLOWS],
    /// Boxes nothing passes through, in the frame of the base: one for each box and bar drawn lit that is
    /// large enough to run into and stands clear of the ground.
    pub blocks: Vec<Block>,
    /// Where each leg and each thing lying on the ground meets the ground.
    pub feet: Vec<Vec3>,
    /// Three corners of the top of every level platform.
    pub decks: Vec<[Vec3; 3]>,
    /// Where each light that is cast sits.
    pub lamps: Vec<(Glow, Vec3)>,
    /// The ground under the base as read so far, for how high each drawn point stands above it.
    floor: Floor,
}

impl<'a> Draft<'a> {
    /// Starts an empty draft on `lot`, drawing in the frame of the base.
    pub fn new(lot: &'a Lot) -> Self {
        Self {
            lot,
            pose: Affine3A::IDENTITY,
            lit: Soup::default(),
            inside: Soup::default(),
            glass: Soup::default(),
            glows: Default::default(),
            blocks: Vec::new(),
            feet: Vec::new(),
            decks: Vec::new(),
            lamps: Vec::new(),
            floor: Floor::default(),
        }
    }

    /// Moves the drawing frame to a piece standing at `spot`: level, its origin `clear` metres
    /// above the highest ground under its `feet`. Without feet the origin is level with the
    /// base centre.
    pub fn stand(&mut self, spot: Spot, feet: &[Vec2], clear: f32) {
        self.pose = self.lot.stand(spot, feet, clear);
    }

    /// Returns where the point `p` of the piece lies in the frame of the base.
    pub fn at(&self, p: Vec3) -> Vec3 {
        self.pose.transform_point3(p)
    }

    /// Returns the height of the ground in the frame of the piece, under its point `at`, given
    /// right and back of its origin.
    pub fn ground(&self, at: Vec2) -> f32 {
        let root = self.at(Vec3::new(at.x, 0.0, at.y));
        self.lot.ground(root.x, root.z) - self.pose.translation.y
    }

    /// Returns the height of the highest ground near the point `at` of the piece, see [`Lot::crest`].
    pub fn crest(&self, at: Vec2) -> f32 {
        let root = self.at(Vec3::new(at.x, 0.0, at.y));
        self.lot.crest(root.x, root.z) - self.pose.translation.y
    }

    /// Returns true when the box `block` of the piece rises above what the ground itself carries.
    fn proud(&self, block: &Block) -> bool {
        let corners = block.corners();
        let top = corners.iter().map(|c| c.y).fold(f32::MIN, f32::max);
        top - self.lowest(&corners.map(|c| c.xz())) > FLUSH.0
    }

    /// Adds what `paint` draws in the frame of the piece to the mesh of `layer`, and makes every box and
    /// bar of it solid that is large enough to run into and rises clear of the ground, at least
    /// [`super::block::SKIN`] thick.
    pub fn paint(&mut self, layer: Layer, paint: impl FnOnce(&mut Soup)) {
        let mut soup = Soup::default();
        paint(&mut soup);
        let pose = self.pose;
        soup.rest(pose, |p| self.floor.rise(self.lot, p));
        let into = match layer {
            Layer::Shell => &mut self.lit,
            Layer::Inside => &mut self.inside,
            Layer::Glass => &mut self.glass,
        };
        into.merge(&soup, pose);
        let solid = soup.boxes().iter().filter(|b| b.bulky() && self.proud(b));
        let moved: Vec<Block> = solid
            .map(|block| block.thickened().moved(self.pose))
            .collect();
        self.blocks.extend(moved);
    }

    /// Adds what `paint` draws in the frame of the piece to the glowing part `glow`.
    pub fn shine(&mut self, glow: Glow, paint: impl FnOnce(&mut Soup)) {
        let mut soup = Soup::default();
        paint(&mut soup);
        self.glows[glow as usize].merge(&soup, self.pose);
    }
}
