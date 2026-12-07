//! The shape of a giant fungus of a cave and the small ones at its foot: a stem that tapers from a bulb and
//! bows, a cap that leans, and the convex parts that make each solid. Every fungus draws its shape from
//! the place of its foot, so its mesh, its collider and its light agree without a seed to carry.

use std::f32::consts::TAU;

use avian3d::prelude::*;
use bevy::prelude::*;

use super::feet::hexagon;
use super::profile::Profile;
use super::stem::cluster_mesh;
use super::tune::{BEND, DROOP, KIN, RIPE, STEM, TILT, TINT};
use crate::universe::hash::{Rng, child};

/// One fungus, in the frame of its cave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shroom {
    /// The middle of the foot of its stem.
    pub base: Vec3,
    /// The control point its stem bows toward.
    pub bend: Vec3,
    /// The top of its stem, under the middle of its cap.
    pub top: Vec3,
    /// The unit way its cap faces.
    pub axis: Vec3,
    /// The radius of its cap, in metres.
    pub cap: f32,
    /// The factor on the colour of its kind, near 1.
    pub tint: f32,
    /// How far it has grown, from 0 a closed button to 1 an old flat cap.
    pub age: f32,
    /// The seed of the wobble of its rim and the tear of its ring.
    pub seed: u64,
}

/// Returns the seed of a fungus whose foot is at `base`.
fn seed_of(base: Vec3) -> u64 {
    let [x, y, z] = base.to_array().map(|c| u64::from(c.to_bits()));
    child(x << 32 | z, y)
}

impl Shroom {
    /// Returns the fungus at `base` with a stem `height` metres tall under a cap `cap` metres wide, of
    /// `age`, its lean, bow, tint and wobble drawn from `seed`.
    pub fn of(base: Vec3, (height, cap): (f32, f32), (age, seed): (f32, u64)) -> Self {
        let mut rng = Rng::new(seed);
        let lean = Vec2::from_angle(rng.unit() as f32 * TAU);
        let side = Vec3::new(lean.x, 0.0, lean.y);
        let axis = (Vec3::Y + side * (rng.unit() as f32 * TILT)).normalize();
        let top = base + axis * height;
        let bow =
            Vec3::new(-lean.y, 0.0, lean.x) * (height * BEND * (2.0 * rng.unit() as f32 - 1.0));
        Self {
            base,
            bend: (base + top) * 0.5 + bow,
            top,
            axis,
            cap,
            tint: 1.0 + TINT * (2.0 * rng.unit() as f32 - 1.0),
            age,
            seed,
        }
    }

    /// Returns the point of the stem a share `t` of the way from its foot to its top.
    pub fn stem_at(&self, t: f32) -> Vec3 {
        let s = 1.0 - t;
        self.base * (s * s) + self.bend * (2.0 * s * t) + self.top * (t * t)
    }

    /// Returns where its gills glow most, just under the middle of its cap.
    pub fn gills(&self) -> Vec3 {
        self.top - self.axis * (self.cap * DROOP)
    }

    /// Returns the corners of its two convex parts: its stem, from the seated foot to its top, and its
    /// cap, from the rim to the crown.
    pub fn hulls(&self) -> [Vec<Vec3>; 2] {
        let foot = hexagon(self.base, self.cap * STEM.0);
        let stem = foot
            .into_iter()
            .chain([self.stem_at(0.5), self.top])
            .collect();
        let turn = Quat::from_rotation_arc(Vec3::Y, self.axis);
        let rim = hexagon(Vec3::ZERO, self.cap)
            .map(|p| self.top + turn * (p - Vec3::Y * (self.cap * DROOP)));
        let crown = self.top + self.axis * (self.cap * Profile::of(self.age).dome);
        let cap = rim.into_iter().chain([crown, self.gills()]).collect();
        [stem, cap]
    }
}

/// Returns the giant fungus at `base` of `size`, a stem height and a cap radius in metres, its shape drawn
/// from the place of its foot.
pub fn giant(base: Vec3, size: (f32, f32)) -> Shroom {
    let seed = seed_of(base);
    let age = RIPE.0 + (RIPE.1 - RIPE.0) * Rng::new(child(seed, 0)).unit() as f32;
    Shroom::of(base, size, (age, seed))
}

/// Returns the giant fungus at `base` of `size` and the small fungi at its foot, the giant first: a
/// cluster drawn from the place of its foot, its small ones of every age from a closed button on, a
/// young one shorter for its cap.
pub fn cluster(base: Vec3, size: (f32, f32)) -> Vec<Shroom> {
    let seed = seed_of(base);
    let first = giant(base, size);
    let mut rng = Rng::new(child(seed, 1));
    let (most, least, largest) = KIN;
    let kin = rng.below(most + 1);
    let small = (0..kin).map(|k| {
        let share = least + (largest - least) * rng.unit() as f32;
        let age = rng.unit() as f32;
        let (height, cap) = (size.0 * share * (0.55 + 0.45 * age), size.1 * share);
        let way = Vec2::from_angle(TAU * (k as f32 + rng.unit() as f32) / kin as f32);
        let out = size.1 * STEM.0 + cap * STEM.0 + size.1 * (0.4 + 0.5 * rng.unit() as f32);
        let foot = base + Vec3::new(way.x * out, -height * 0.08, way.y * out);
        Shroom::of(foot, (height, cap), (age, child(seed, 2 + u64::from(k))))
    });
    std::iter::once(first).chain(small).collect()
}

/// One cluster of giant fungi of a cave, built to be put in the world on its own and picked.
pub struct Fungus {
    /// Its place among the clusters of its cave, which names it.
    pub idx: usize,
    /// The foot of its giant, in the frame of the cave: where it stands.
    pub base: Vec3,
    /// Its mesh, laid around its foot.
    pub mesh: Mesh,
    /// Its collider, around its foot: a stem and a cap for each fungus.
    pub collider: Option<Collider>,
    /// How many fungi it holds.
    pub caps: u32,
}

impl Fungus {
    /// Builds cluster `idx` of a cave, its giant at `base` of `size`, in the linear colour `tone`.
    pub fn grow(idx: usize, base: Vec3, size: (f32, f32), tone: [f32; 4]) -> Self {
        let shrooms = cluster(base, size);
        let hulls = shrooms.iter().flat_map(Shroom::hulls).filter_map(|points| {
            let local: Vec<Vec3> = points.iter().map(|p| *p - base).collect();
            Collider::convex_hull(&local).map(|hull| (Vec3::ZERO, Quat::IDENTITY, hull))
        });
        let parts: Vec<_> = hulls.collect();
        Self {
            idx,
            base,
            mesh: cluster_mesh(&shrooms, tone),
            collider: (!parts.is_empty()).then(|| Collider::compound(parts)),
            caps: shrooms.len() as u32,
        }
    }
}
