//! The solid ground: the one height that whatever stands, lands, rests or looks at the ground reads.
//!
//! Today it is the finest drawn ground, its 2 m triangles, with the digs taken out of its vertices,
//! as [`Drawn::dug_height`] gives it: the floor of a hole where one was dug. Ground that a height
//! field cannot hold comes in behind this same query, so its readers never change.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use crate::space::{Anchor, Frame};
use crate::universe::BodyId;
use crate::world::digs::Digs;
use crate::world::{Drawn, Terrain};

/// The solid ground of the planet a terrain view shows: its drawn ground, dug where it was dug.
#[derive(Clone, Copy)]
pub struct Solid<'a> {
    /// The height field.
    terrain: &'a Terrain,
    /// The digs and the planet they are read on, only when that planet has a dig.
    dug: Option<(&'a Digs, BodyId)>,
}

impl<'a> Solid<'a> {
    /// Returns the ground of `terrain` with the digs of `planet` taken out of it. Without a dig on that
    /// planet it is the bare drawn ground, and no dig is read again.
    pub fn new(terrain: &'a Terrain, digs: Option<&'a Digs>, planet: Option<BodyId>) -> Self {
        let dug = digs
            .zip(planet)
            .filter(|(digs, planet)| digs.all().iter().any(|stamp| stamp.planet == *planet));
        Self { terrain, dug }
    }

    /// Returns the ground of `terrain` on the planet `anchor` is fixed to, dug by `digs`. Off a
    /// planet frame no dig is read.
    pub fn under(terrain: &'a Terrain, anchor: &Anchor, digs: Option<&'a Digs>) -> Self {
        let planet = match anchor.frame {
            Frame::Surface(body) => Some(body),
            _ => None,
        };
        Self::new(terrain, digs, planet)
    }

    /// Returns the height field the ground is read from.
    pub fn terrain(&self) -> &'a Terrain {
        self.terrain
    }

    /// Returns the height above sea level of the ground at chart position `at` of a vertex of the
    /// finest grid: the terrain height there less the depth dug under it.
    pub fn vertex(&self, at: Vec2) -> f32 {
        let height = self.terrain.height(at.x, at.y);
        let Some((digs, planet)) = self.dug else {
            return height;
        };
        let dir = self.terrain.embed(at.x, 0.0, at.y).normalize_or(DVec3::Y);
        height - digs.depth_at(planet, dir, self.terrain.globe().radius())
    }

    /// Returns the height above sea level of the solid ground under chart point `chart`: the floor of
    /// the hole where one was dug, the drawn ground elsewhere.
    pub fn floor(&self, chart: Vec3) -> f32 {
        self.on(Drawn::FINE, chart)
    }

    /// Returns the height above sea level of the solid ground under chart point `chart` as `grid`
    /// draws it, for a reader that must touch a coarser mesh drawn there.
    pub fn on(&self, grid: Drawn, chart: Vec3) -> f32 {
        match self.dug {
            Some(dug) => grid.dug_height(self.terrain, dug, chart.xz()),
            None => grid.height(self.terrain, chart.xz()),
        }
    }
}

/// The solid ground as a system reads it: the terrain view, the digs and the planet of the anchor.
#[derive(SystemParam)]
pub struct SolidGround<'w> {
    /// The terrain view.
    terrain: Option<Res<'w, Terrain>>,
    /// The holes dug on every planet.
    digs: Option<Res<'w, Digs>>,
    /// The render anchor, which names the planet.
    anchor: Option<Res<'w, Anchor>>,
}

impl SolidGround<'_> {
    /// Returns the solid ground, or nothing while no terrain is loaded. Without an anchor no dig is read.
    pub fn solid(&self) -> Option<Solid<'_>> {
        let terrain = self.terrain.as_deref()?;
        let digs = self.digs.as_deref();
        Some(match self.anchor.as_deref() {
            Some(anchor) => Solid::under(terrain, anchor, digs),
            None => Solid::new(terrain, digs, None),
        })
    }

    /// Returns true when the solid ground may have changed since the system last ran: a new terrain
    /// view or a new dig. A cache of it is cleared then.
    pub fn changed(&self) -> bool {
        let terrain = self.terrain.as_ref().is_some_and(|t| t.is_changed());
        terrain || self.digs.as_ref().is_some_and(|d| d.is_changed())
    }
}

#[cfg(test)]
#[path = "solid_tests.rs"]
mod tests;
