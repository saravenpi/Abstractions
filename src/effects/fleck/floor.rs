//! The ground under a fleck, read through the anchor: how far over it the fleck is, which way is up
//! from it, and whether it is dry. It is the drawn terrain with the digs taken out of it, so a fleck
//! thrown into a hole lands in the hole, or the sea over it, or the plane of a cave floor the fleck was
//! given.

use bevy::prelude::*;

use crate::space::{Anchor, Frame, altitude, up};
use crate::world::digs::Digs;
use crate::world::{Drawn, Terrain};

/// Metres between the three points the slope of the terrain under a fleck is read from.
const SPAN: f32 = 0.5;

/// The ground a fleck meets: how far its middle is over it, the unit up of it, and whether it is dry
/// land rather than the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Under {
    /// Metres from the ground up to the middle of the fleck, along the up of the ground.
    pub clear: f32,
    /// The unit up of the ground.
    pub normal: Vec3,
    /// True over dry land.
    pub dry: bool,
}

/// The planet the flecks fly over.
#[derive(Clone, Copy)]
pub struct Floor<'a> {
    /// The anchor, mapping render positions to the planet.
    pub anchor: &'a Anchor,
    /// The terrain.
    pub terrain: &'a Terrain,
    /// The holes dug in it, when there are any.
    pub digs: Option<&'a Digs>,
}

impl<'a> Floor<'a> {
    /// Returns the planet under `anchor` with the ground of `terrain` dug by `digs`, or nothing while
    /// no anchor or no terrain is loaded.
    pub fn over(
        anchor: Option<&'a Anchor>,
        terrain: Option<&'a Terrain>,
        digs: Option<&'a Digs>,
    ) -> Option<Self> {
        let (anchor, terrain) = anchor.zip(terrain)?;
        Some(Self {
            anchor,
            terrain,
            digs,
        })
    }

    /// Returns the height above sea level of the drawn ground under render position `pos`: the floor of
    /// the hole where the planet of the anchor was dug there.
    fn ground(&self, pos: Vec3) -> f32 {
        let at = self.terrain.locate(self.anchor.to_frame(pos));
        match (self.digs, self.anchor.frame) {
            (Some(digs), Frame::Surface(planet)) => {
                Drawn::FINE.dug_height(self.terrain, (digs, planet), at.xz())
            }
            _ => self.terrain.mesh_height(at.x, at.z),
        }
    }

    /// Returns how many metres under the drawn ground render position `pos` lies, negative over it.
    pub fn depth(&self, pos: Vec3) -> f32 {
        self.ground(pos) - altitude(self.anchor, self.terrain.globe(), pos)
    }

    /// Returns the unit up at render position `pos`.
    pub fn up(&self, pos: Vec3) -> Vec3 {
        up(self.anchor, pos)
    }

    /// Returns the ground under render position `pos`: the drawn terrain or the sea over it. Its slope
    /// is read from three points of the drawn ground round it, and only when the fleck is near it.
    pub fn under(&self, pos: Vec3, near: f32) -> Under {
        let sea = self.terrain.globe().sea_level();
        let height = self.ground(pos);
        let vertical = self.up(pos);
        let clear = altitude(self.anchor, self.terrain.globe(), pos) - height.max(sea);
        let dry = height > sea;
        if clear > near || !dry {
            return Under {
                clear,
                normal: vertical,
                dry,
            };
        }
        let (u, v) = vertical.any_orthonormal_pair();
        let on = |p: Vec3| p + vertical * self.depth(p);
        let (a, b, c) = (on(pos), on(pos + u * SPAN), on(pos + v * SPAN));
        let normal = (b - a).cross(c - a).normalize_or(vertical);
        let normal = if normal.dot(vertical) < 0.0 {
            -normal
        } else {
            normal
        };
        let clear = clear * normal.dot(vertical);
        Under { clear, normal, dry }
    }
}
