//! Where a thing rests on dug ground. The ground is read from its heights, the craters and the bricks
//! of the dug regions, never from a collider, which lags a dig by a frame or more. Only ground that was
//! dug moves a thing: what lies on a rock, a floor or in a cave stays where it is, and so does a thing
//! with no floor in reach.

use bevy::math::DVec3;

use super::tune::{DROP, DUG, LIFT, SLACK};
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;
use crate::world::digs::Digs;
use crate::world::vox::{Bed, Lit};
use crate::world::{Solid, Terrain};

/// The ground a thing rests on, as it is read: the heights, the craters and the dug regions.
#[derive(Clone, Copy)]
pub struct Under<'a> {
    /// The terrain view.
    pub terrain: &'a Terrain,
    /// The render anchor, which names the planet.
    pub anchor: &'a Anchor,
    /// The craters of every planet.
    pub digs: Option<&'a Digs>,
    /// The living dug regions.
    pub lit: Option<&'a Lit>,
}

impl Under<'_> {
    /// Returns where a thing whose underside is at planet position `base` on `body` rests in a
    /// crater: on the floor of the crater straight under it, when craters lowered the ground there
    /// and it hangs over that floor by no more than [`DROP`] metres. Nothing on undug ground, and
    /// nothing for a thing under the ground, which a cave holds.
    fn pit(&self, body: BodyId, base: DVec3) -> Option<DVec3> {
        let (terrain, digs) = (self.terrain, self.digs?);
        let chart = terrain.locate(base);
        let way = terrain.embed(chart.x, 0.0, chart.z).normalize_or(DVec3::Y);
        if digs.depth_at(body, way, terrain.globe().radius()) <= DUG {
            return None;
        }
        let floor = Solid::under(terrain, self.anchor, self.digs).floor(chart);
        let drop = chart.y - floor;
        (drop > SLACK && drop <= DROP).then(|| terrain.embed(chart.x, floor, chart.z))
    }

    /// Returns where a thing whose underside is at planet position `base` rests on the ground of a
    /// dug region that lies `height` metres above sea level there: down on it when the ground there
    /// was lowered and the thing hangs over it, up on it when a fill buried the thing. Nothing when
    /// it rests there already, and nothing over ground the region left as it was, where a thing
    /// above the ground lies on something.
    fn hole(&self, base: DVec3, height: f64) -> Option<DVec3> {
        let chart = self.terrain.locate(base);
        let (gap, slack) = (f64::from(chart.y) - height, f64::from(SLACK));
        let land = f64::from(self.terrain.mesh_height(chart.x, chart.z));
        let dug = land - height > f64::from(DUG);
        let moved = gap < -slack || (dug && gap > slack);
        let floor = self.terrain.globe().radius() + height;
        moved.then(|| base.normalize_or(DVec3::Y) * floor)
    }

    /// Returns the planet position a thing whose underside is at `base` moves to so that it rests
    /// on dug ground: the floor of the dug region under it, or over it when a fill buried it, else
    /// the floor of the crater under it when `craters` says one may have changed. Nothing when it
    /// already rests there, when the ground under it was never dug, off the surface of a planet,
    /// and when no floor lies within reach: it stays where it is.
    pub fn rest(&self, base: DVec3, craters: bool) -> Option<DVec3> {
        let Frame::Surface(body) = self.anchor.frame else {
            return None;
        };
        let bed = |lit: &Lit| lit.bed(body, base, (LIFT, DROP));
        match self.lit.map_or(Bed::Field, bed) {
            Bed::Lost => None,
            Bed::Field => craters.then(|| self.pit(body, base)).flatten(),
            Bed::Floor(height) => self.hole(base, height),
        }
    }
}
