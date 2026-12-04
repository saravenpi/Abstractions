//! The ore of the rock of a cave. Veins wind through its walls, floor and roof as the bands of the vein
//! field of the planet, [`Vein`], the field a dug wall reads too, so a vein runs on unbroken from a cave
//! into the rock the robot digs. Each band is coloured with the tone of the mineral the deep veins of
//! the planet hold there, the same list and tones the rest of the game uses. The mineral nodes of the
//! cave grow where the veins run, see [`super::minerals`], and rarer minerals lie deeper, since a rare
//! one needs a deep vein, see [`Mineral::mined_on`].

use bevy::math::DVec3;
use bevy::prelude::*;

use super::buf::ShellBuf;
use super::tube::Tube;
use crate::world::Terrain;
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, Vein, mined_vein};

/// The veins of one cave and the minerals they carry: the vein field of the planet, read in the frame
/// of the cave.
pub struct Ores<'a> {
    /// The view of the planet the cave was found in.
    terrain: &'a Terrain,
    /// The frame of the cave.
    frame: &'a Frame,
    /// The vein field of the planet.
    vein: Vein,
}

impl<'a> Ores<'a> {
    /// Returns the veins of a cave lying in `frame` on the planet `terrain` views.
    pub fn new(terrain: &'a Terrain, frame: &'a Frame) -> Self {
        let globe = terrain.globe();
        Self {
            terrain,
            frame,
            vein: Vein::new(globe.record(), globe.seed()),
        }
    }

    /// Returns frame position `p` in metres from the planet centre.
    fn planet(&self, p: Vec3) -> DVec3 {
        self.frame.origin + self.frame.rot * p.as_dvec3()
    }

    /// Returns how near frame position `p` lies to the middle of a vein: 1 on it, 0 out of every vein,
    /// the value a dig reads at the same place.
    pub fn closeness(&self, p: Vec3) -> f32 {
        self.vein.closeness(self.planet(p))
    }

    /// Returns the metres of ground over frame position `p`, down the normal from the drawn ground, as
    /// a dig counts them: none above the ground.
    pub fn depth(&self, p: Vec3) -> f32 {
        Vein::depth(self.terrain, self.planet(p)).max(0.0)
    }

    /// Returns the mineral of the vein at frame position `p`: quartz where the planet has none.
    pub fn mineral(&self, p: Vec3) -> Mineral {
        let globe = self.terrain.globe();
        mined_vein(globe.record(), globe.seed(), self.planet(p), self.depth(p))
            .unwrap_or(Mineral::Quartz)
    }

    /// Returns the mineral and the share of its colour the wall takes at frame position `p`, as a dug
    /// wall at the same place takes them: nothing in the soil or between the veins. The depth, which
    /// reads the ground, is measured only inside a vein.
    pub fn tint(&self, p: Vec3) -> Option<(Mineral, f32)> {
        let at = self.planet(p);
        if self.vein.closeness(at) <= 0.0 {
            return None;
        }
        self.vein.tint(at, self.depth(p))
    }
}

/// Paints the veins of `ores` into the rock of every ring of `tubes`.
pub fn paint(buf: &mut ShellBuf, tubes: &[&Tube], ores: &Ores) {
    for &i in tubes.iter().flat_map(|tube| tube.rings.iter().flatten()) {
        if let Some((mineral, share)) = ores.tint(buf.position(i)) {
            buf.tint(i, mineral.linear(), share);
        }
    }
}
