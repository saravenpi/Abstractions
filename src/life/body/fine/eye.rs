//! Eyeballs: a pale sclera, an iris with its fibres and a dark edge, and a pupil shaped by the life of
//! the species: a bar for grazers that watch the horizon, a slit for hunters that wait or hunt in the
//! dark, a round one for the others. A small pale catchlight is painted high on the eye, so it reads
//! as an eye from afar; the wet highlight comes from the gloss of its material.

use std::f32::consts::{PI, TAU};

use bevy::math::Vec3;

use super::Look;
use super::math::{ease, mix, noise, shade};
use super::sheet::Skin;
use super::socket::{AROUND, Gaze, IRIS, gaze, oval};
use super::tune::CATCH;
use crate::life::{Activity, Guild};

/// Iris colours a species draws from: amber, gold, green, ice blue, brown and red.
const IRISES: [[f32; 3]; 6] = [
    [0.75, 0.42, 0.05],
    [0.80, 0.62, 0.10],
    [0.22, 0.48, 0.14],
    [0.42, 0.60, 0.74],
    [0.30, 0.16, 0.07],
    [0.62, 0.12, 0.05],
];

/// Colour of a pupil.
const PUPIL: [f32; 3] = [0.012, 0.01, 0.01];

/// Colour of the catchlight.
const LIGHT: [f32; 3] = [0.95, 0.95, 0.92];

/// Colour of the sclera at the edge of the iris.
const SCLERA: [f32; 3] = [0.66, 0.62, 0.55];

/// Colour of the sclera at the back of the eye.
const VEINED: [f32; 3] = [0.5, 0.26, 0.22];

/// The rings of an eyeball from the middle of the pupil to its back: share of the pupil radius, and
/// radians added.
const ROWS: [(f32, f32); 13] = [
    (0.0, 0.0),
    (0.6, 0.0),
    (1.0, 0.0),
    (1.0, 0.035),
    (0.5, 0.5 * (IRIS - 0.04)),
    (0.0, IRIS - 0.04),
    (0.0, IRIS),
    (0.0, IRIS + 0.06),
    (0.0, 1.0),
    (0.0, 1.5),
    (0.0, 2.1),
    (0.0, 2.7),
    (0.0, PI),
];

/// The colours of one eye: its iris, the half width and half height of its pupil in radians, and the
/// seed of its fibres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Iris {
    /// Linear RGB colour.
    colour: [f32; 3],
    /// Half width of the pupil in radians.
    wide: f32,
    /// Half height of the pupil in radians.
    tall: f32,
    /// Seed of the fibres.
    seed: u64,
}

impl Iris {
    /// Returns the iris of the species of `look`: a seeded colour, and the pupil of its diet and hours.
    fn of(look: &Look) -> Self {
        let role = &look.species.role;
        let dark = role.activity != Activity::Day;
        let (wide, tall) = match role.guild {
            Guild::Grazer | Guild::Browser | Guild::Granivore => (0.5, 0.14),
            Guild::Ambusher => (0.09, 0.5),
            Guild::Hunter if dark => (0.12, 0.5),
            _ if dark => (0.36, 0.36),
            _ => (0.27, 0.27),
        };
        let pick = (look.roll(0x1215) * IRISES.len() as f32) as usize;
        Self {
            colour: IRISES[pick.min(IRISES.len() - 1)],
            wide,
            tall,
            seed: look.seed,
        }
    }

    /// Returns the colour of the eye that sits as `gaze` at the point `p` of its ball.
    fn tone(&self, gaze: &Gaze, p: Vec3) -> [f32; 3] {
        let out = (p - gaze.heart).normalize_or(gaze.axis);
        let angle = out.dot(gaze.axis).clamp(-1.0, 1.0).acos();
        let turn = out.dot(gaze.up).atan2(out.dot(gaze.side));
        let pupil = oval(self.wide, self.tall, turn);
        let fibre = noise(self.seed, Vec3::new(turn * 9.0, angle * 6.0, 0.0));
        let rim = ease((angle - pupil) / (IRIS - pupil).max(1e-3));
        let sky = gaze.axis * CATCH.0.cos() + gaze.up * CATCH.0.sin();
        match angle {
            _ if out.dot(sky) > CATCH.1.cos() => LIGHT,
            a if a < pupil + 0.018 => PUPIL,
            a if a < IRIS - 0.02 => shade(self.colour, (0.75 + 0.6 * fibre) * (1.0 - 0.35 * rim)),
            a if a < IRIS + 0.03 => shade(self.colour, 0.2),
            a => mix(SCLERA, VEINED, ease((a - IRIS) / 1.6)),
        }
    }
}

/// Returns the near skin of the eye at part `index` of the species of `look`.
pub fn ball(look: &Look, index: usize) -> Skin {
    let gaze = gaze(look, index);
    let iris = Iris::of(look);
    let ring = |&(share, more): &(f32, f32)| {
        (0..AROUND)
            .map(|i| (i as f32 + 0.5) / AROUND as f32 * TAU)
            .map(|turn| gaze.at(share * oval(iris.wide, iris.tall, turn) + more, turn))
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = ROWS.iter().map(ring).collect();
    let mut skin = Skin::default();
    let first = skin.tube(&rings, look.tile);
    skin.paint(first, |p, _| iris.tone(&gaze, p));
    skin
}
