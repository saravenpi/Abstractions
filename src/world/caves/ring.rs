//! The cross-section of a cave tube: a ring of [`RING_SIDES`] vertices around a station, from the right
//! wall over the vault to the left wall and back along the floor. The vault is an ellipse sampled at
//! even turns of its normal, so a tall slot is as round at its roof as a wide tube; the floor is a flat
//! trough whose sides curve up into the walls; a lava tube has a bench along its right wall. The rock
//! is pushed in and out by smooth Perlin noise, large swells and smaller detail, both far wider than
//! the 1 to 2 m between vertices, so no vertex juts out alone; the floor stays level.

use std::f32::consts::{PI, TAU};

use bevy::math::DVec3;
use bevy::prelude::*;
use noise::{NoiseFn, Perlin};

use super::kind::CaveKind;
use super::layout::FLOOR;
use super::station::Station;

/// Number of vertices around each ring: 11.25 degrees of turn between two.
pub const RING_SIDES: usize = 32;

/// The vertices of one cross-section ring, from the right wall over the roof to the left wall and the floor.
pub type Ring = [Vec3; RING_SIDES];

/// Metres of the wavelength of the large swells of the rock.
const SWELL: f64 = 7.5;

/// Metres of the wavelength of the smaller detail of the rock: over twice the spacing of the rings.
const DETAIL: f64 = 3.6;

/// Share of the radius the large swells push the rock in or out.
const SWELL_SHARE: f32 = 0.10;

/// Share of the radius the smaller detail pushes the rock in or out.
const DETAIL_SHARE: f32 = 0.025;

/// The noise that shapes the rock of one cave, and how rough the rock of its kind is.
pub struct Grain {
    /// The kind of cave.
    pub kind: CaveKind,
    /// Seeded Perlin noise.
    noise: Perlin,
    /// Factor on the push: ice and lava tubes are smooth, crevices rough.
    rough: f32,
}

impl Grain {
    /// Returns the grain of a cave of `kind` and `seed`.
    pub fn new(kind: CaveKind, seed: u64) -> Self {
        let rough = match kind {
            CaveKind::Ice => 0.4,
            CaveKind::LavaTube => 0.45,
            CaveKind::Sea => 0.9,
            CaveKind::Crevice => 1.2,
            CaveKind::Karst | CaveKind::Grotto => 1.0,
        };
        Self {
            kind,
            noise: Perlin::new((seed ^ (seed >> 32)) as u32),
            rough,
        }
    }

    /// Returns the share of its radius the rock at `p` is pushed out, or in when negative.
    fn push(&self, p: Vec3) -> f32 {
        let q = p.as_dvec3();
        let swell = self.noise.get((q / SWELL).to_array()) as f32;
        let detail = self.noise.get((q / DETAIL + DVec3::splat(17.3)).to_array()) as f32;
        (swell * SWELL_SHARE + detail * DETAIL_SHARE) * self.rough
    }
}

/// Returns the point of an ellipse of half-axes `rx` and `ry` whose outward normal turns `psi` from
/// the right: even turns of the normal give even facets however flat the ellipse.
fn vault(psi: f32, (rx, ry): (f32, f32)) -> Vec2 {
    let (c, s) = (psi.cos(), psi.sin());
    Vec2::new(rx * rx * c, ry * ry * s) / (rx * rx * c * c + ry * ry * s * s).sqrt().max(1e-4)
}

/// Returns the point of the floor trough at turn `theta`, past half a turn: [`FLOOR`] of the
/// half-height deep, flat across the middle and curving up into the walls.
fn trough(theta: f32, (rx, ry): (f32, f32)) -> Vec2 {
    let c = theta.cos();
    Vec2::new(rx * c.signum() * c.abs().sqrt(), FLOOR * ry * theta.sin())
}

/// Returns the share of the radius the bench of a lava tube takes in at turn `theta`: a ledge along
/// the lower right wall, as a lava flow leaves when it drains (<https://caves.org/virtualcave/flow-ledge/>).
/// It spreads over about six sides of a ring, so the wall rounds into it and never folds.
fn bench(kind: CaveKind, theta: f32) -> f32 {
    let off = ((theta + 0.35 + PI).rem_euclid(TAU) - PI) / 0.6;
    match kind {
        CaveKind::LavaTube => 1.0 - 0.15 * (-off * off).exp(),
        _ => 1.0,
    }
}

/// Returns the offset of vertex `s` of a ring of half-sizes `size` from its centre, in metres right
/// and up, before the rock is pushed.
pub fn profile(s: usize, size: (f32, f32), kind: CaveKind) -> Vec2 {
    let theta = TAU * s as f32 / RING_SIDES as f32;
    let flat = if theta <= PI {
        vault(theta, size)
    } else {
        trough(theta, size)
    };
    flat * bench(kind, theta)
}

/// Returns how much of the push of the rock a point `up` half-heights over the centre of its ring
/// takes: none on the floor, all from a little above it.
fn lift(up: f32) -> f32 {
    let t = ((up + FLOOR) / (0.6 * FLOOR)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the ring of `station`, its rock pushed by `grain`.
pub fn ring(station: &Station, grain: &Grain) -> Ring {
    let node = station.node;
    std::array::from_fn(|s| {
        let flat = profile(s, (node.rx, node.ry), grain.kind);
        let out = station.right * flat.x + station.up * flat.y;
        let base = node.pos + out;
        base + out * (grain.push(base) * lift(flat.y / node.ry.max(0.1)))
    })
}
