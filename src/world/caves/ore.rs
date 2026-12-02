//! The ore of the rock of a cave. Veins wind through its walls, floor and roof as bands where a smooth
//! noise field crosses zero, each coloured with the tone of the mineral the deep veins of the planet
//! hold there, the same list and tones the rest of the game uses. The mineral nodes of the cave grow
//! where the veins run, as ore shows in the walls of Deep Rock Galactic
//! (<https://deeprockgalactic.fandom.com/wiki/Ores?oldid=2185>): more of them in a longer and deeper
//! cave, and rarer minerals deeper, since a rare one needs a deep vein, see [`Mineral::mined_on`].

use bevy::prelude::*;
use noise::{NoiseFn, Perlin};

use super::buf::ShellBuf;
use super::kind::CaveKind;
use super::plan::CavePlan;
use super::ring::RING_SIDES;
use super::station::SUB;
use super::tube::Tube;
use crate::world::Globe;
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, STONE_TONES, mined_vein};

/// Metres of the wavelength of the field the veins follow.
const VEIN_SPAN: f64 = 9.0;

/// Value of the field under which a point lies in a vein: about a metre wide.
const VEIN_WIDTH: f32 = 0.11;

/// Metres of rock counted over the shallowest part of a cave: its walls are deep rock already.
const DEEP: f32 = 3.0;

/// Metres two mineral nodes stand apart at the least.
const SPACING: f32 = 3.5;

/// The vertex of a ring in the middle of its floor.
const FLOOR_SIDE: usize = RING_SIDES * 3 / 4;

/// Salt that keeps the veins apart from the swells of the rock.
const VEIN_SALT: u32 = 0x5EA4_0E1E;

/// The veins of one cave and the minerals they carry.
pub struct Ores<'a> {
    /// The planet.
    globe: &'a Globe,
    /// The frame of the cave.
    frame: &'a Frame,
    /// Height of the entrance in metres above the sea.
    entry_y: f32,
    /// The field the veins follow.
    noise: Perlin,
}

/// A place on the wall of a cave where a mineral node grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// Where it grows, on the wall, in the cave frame.
    pub pos: Vec3,
    /// The way into the cave from there.
    pub inward: Vec3,
    /// The mineral of the vein there.
    pub mineral: Mineral,
    /// Metres of rock over it, as the veins count it.
    pub depth: f32,
}

impl<'a> Ores<'a> {
    /// Returns the veins of the cave of `plan`, lying in `frame` on `globe`.
    pub fn new(globe: &'a Globe, frame: &'a Frame, plan: &CavePlan) -> Self {
        Self {
            globe,
            frame,
            entry_y: plan.entry_y,
            noise: Perlin::new((plan.seed >> 7) as u32 ^ VEIN_SALT),
        }
    }

    /// Returns how near frame position `p` lies to the middle of a vein: 1 on it, 0 out of every vein.
    fn closeness(&self, p: Vec3) -> f32 {
        let field = self.noise.get((p.as_dvec3() / VEIN_SPAN).to_array()) as f32;
        (1.0 - field.abs() / VEIN_WIDTH).max(0.0)
    }

    /// Returns the metres of rock over frame position `p` as the veins count it: deeper as the cave
    /// goes down from its entrance.
    pub fn depth(&self, p: Vec3) -> f32 {
        DEEP + (self.entry_y - p.y).max(0.0) * 0.5
    }

    /// Returns the mineral of the vein at frame position `p`: quartz where the planet has none.
    pub fn mineral(&self, p: Vec3) -> Mineral {
        let world = self.frame.origin + self.frame.rot * p.as_dvec3();
        let record = self.globe.record();
        mined_vein(record, self.globe.seed(), world, self.depth(p)).unwrap_or(Mineral::Quartz)
    }
}

/// Paints the veins of `ores` into the rock of every ring of `tubes`.
pub fn paint(buf: &mut ShellBuf, tubes: &[&Tube], ores: &Ores) {
    for &i in tubes.iter().flat_map(|tube| tube.rings.iter().flatten()) {
        let p = buf.position(i);
        let near = ores.closeness(p);
        if near > 0.0 {
            buf.tint(i, STONE_TONES[ores.mineral(p) as usize], near.sqrt() * 0.85);
        }
    }
}

/// Returns every vertex of the rings of `tubes` a node may grow at, with the way into the cave there
/// and how near it lies to a vein: not by the mouth of the first tube, not in the middle of a floor.
fn candidates(buf: &ShellBuf, tubes: &[&Tube], ores: &Ores) -> Vec<(f32, Vec3, Vec3)> {
    let mut out = Vec::new();
    for (t, tube) in tubes.iter().enumerate() {
        let rings = tube.rings.iter().zip(&tube.stations).enumerate();
        for (_, (ring, station)) in rings.filter(|(k, _)| t > 0 || *k >= 2 * SUB) {
            let walls = ring
                .iter()
                .enumerate()
                .filter(|(s, _)| !(FLOOR_SIDE - 1..=FLOOR_SIDE + 1).contains(s));
            out.extend(walls.map(|(_, &i)| {
                let p = buf.position(i);
                (
                    ores.closeness(p),
                    p,
                    (station.node.pos - p).normalize_or(Vec3::Y),
                )
            }));
        }
    }
    out
}

/// Returns how many mineral nodes the cave of `plan` grows along `rings` rings reaching `deepest`
/// metres of rock: one per four rings and one per three metres of depth, more in a crystal grotto.
fn count(plan: &CavePlan, rings: usize, deepest: f32) -> usize {
    let base = rings as f32 / 4.0 + deepest / 3.0;
    let grotto = if plan.kind == CaveKind::Grotto {
        1.4
    } else {
        1.0
    };
    (base * grotto).clamp(8.0, 28.0) as usize
}

/// Returns the sites of the mineral nodes of the cave of `plan` on the rings of `tubes`: the vertices
/// nearest the middle of a vein, [`SPACING`] metres apart at the least.
pub fn sites(buf: &ShellBuf, tubes: &[&Tube], (ores, plan): (&Ores, &CavePlan)) -> Vec<Site> {
    let mut found = candidates(buf, tubes, ores);
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let deepest = found.iter().map(|c| ores.depth(c.1)).fold(0.0, f32::max);
    let want = count(plan, found.len() / (RING_SIDES - 3), deepest);
    let mut out: Vec<Site> = Vec::with_capacity(want);
    for (_, pos, inward) in found {
        if out.len() >= want {
            break;
        }
        if out.iter().all(|site| site.pos.distance(pos) >= SPACING) {
            let (mineral, depth) = (ores.mineral(pos), ores.depth(pos));
            out.push(Site {
                pos,
                inward,
                mineral,
                depth,
            });
        }
    }
    out
}
