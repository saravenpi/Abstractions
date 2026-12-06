//! The head: a sealed pressure helmet. A round shell locks onto the collar of the suit with a
//! neck ring and two orange latches. A dark glass visor covers the whole front (see `visor`), so
//! no face shows. Under it a chin piece holds the speaker grille the voice comes out of, a slatted
//! breathing vent sits on each cheek, the helmet lamp sits on the right temple and the slate
//! life support port sits on the back.

use bevy::prelude::*;

use crate::avatar::tune::{ACCENT, DARK, HEAD, SHADE, SHELL};
use crate::skin::{Detail, Disc, Plate, Ring, Section, Soup, discs, loft, plates};

/// Height of the middle of the head above the neck joint, in meters.
const MID: f32 = HEAD.0;

/// Power of the outline of every ring of the shell: 2 is round, more is squarer.
pub(super) const ROUND: f32 = 2.6;

/// The shell from its rim to its crown: height above the neck joint, half width, half depth.
const DOME: [Section; 6] = [
    Section::new(MID - HEAD.1[1], 0.115, 0.105),
    Section::new(0.075, 0.168, 0.145),
    Section::new(MID, HEAD.1[0], HEAD.1[2]),
    Section::new(0.285, 0.165, 0.145),
    Section::new(0.33, 0.125, 0.115),
    Section::new(MID + HEAD.1[1], 0.06, 0.06),
];

/// Middle of the housing of the helmet lamp on the right temple, and its half extents, in meters.
const LAMP: ([f32; 3], [f32; 3]) = ([0.174, 0.25, -0.03], [0.018, 0.02, 0.035]);

/// The lens of the helmet lamp, on the front of its housing. It glows, so it is a mesh of its own.
const LENS: Disc = Disc::new(
    [LAMP.0[0], LAMP.0[1], LAMP.0[2] - LAMP.1[2] - 0.001],
    Vec3::Z,
    [0.012, 0.004],
    [1.0, 1.0, 1.0],
);

/// Number of triangles of the lens: its side and its two lids.
#[cfg(test)]
pub const LENS_TRIANGLES: usize = 4 * LENS.sides as usize;

/// The chin piece and the three dark slats of the speaker grille on it, a breathing vent on each
/// cheek with two slate slats across it, the lamp housing, the latches of the neck ring, and the
/// slate life support port with its two dark vents on the back.
const PLATES: [Plate; 16] = [
    Plate::new([0.0, 0.067, -0.138], [0.06, 0.027, 0.014], [SHADE, SHADE]),
    Plate::new([0.0, 0.054, -0.153], [0.042, 0.004, 0.003], [DARK, DARK])
        .cut(0.0)
        .fine(),
    Plate::new([0.0, 0.067, -0.153], [0.042, 0.004, 0.003], [DARK, DARK])
        .cut(0.0)
        .fine(),
    Plate::new([0.0, 0.08, -0.153], [0.042, 0.004, 0.003], [DARK, DARK])
        .cut(0.0)
        .fine(),
    Plate::new([0.122, 0.07, -0.108], [0.03, 0.022, 0.012], [DARK, SHADE]).turned(0.0, -0.8, 0.0),
    Plate::new([-0.122, 0.07, -0.108], [0.03, 0.022, 0.012], [DARK, SHADE]).turned(0.0, 0.8, 0.0),
    Plate::new(
        [0.131, 0.062, -0.117],
        [0.022, 0.004, 0.002],
        [SHADE, SHADE],
    )
    .turned(0.0, -0.8, 0.0)
    .cut(0.0)
    .fine(),
    Plate::new(
        [0.131, 0.078, -0.117],
        [0.022, 0.004, 0.002],
        [SHADE, SHADE],
    )
    .turned(0.0, -0.8, 0.0)
    .cut(0.0)
    .fine(),
    Plate::new(
        [-0.131, 0.062, -0.117],
        [0.022, 0.004, 0.002],
        [SHADE, SHADE],
    )
    .turned(0.0, 0.8, 0.0)
    .cut(0.0)
    .fine(),
    Plate::new(
        [-0.131, 0.078, -0.117],
        [0.022, 0.004, 0.002],
        [SHADE, SHADE],
    )
    .turned(0.0, 0.8, 0.0)
    .cut(0.0)
    .fine(),
    Plate::new(LAMP.0, LAMP.1, [DARK, SHADE]),
    Plate::new([0.128, 0.008, 0.0], [0.008, 0.012, 0.018], [ACCENT, ACCENT])
        .cut(0.0)
        .fine(),
    Plate::new(
        [-0.128, 0.008, 0.0],
        [0.008, 0.012, 0.018],
        [ACCENT, ACCENT],
    )
    .cut(0.0)
    .fine(),
    Plate::new(
        [0.0, MID + 0.015, 0.143],
        [0.075, 0.055, 0.01],
        [SHADE, SHADE],
    )
    .cut(0.0)
    .fine(),
    Plate::new([0.0, MID + 0.035, 0.15], [0.05, 0.008, 0.005], [DARK, DARK])
        .cut(0.0)
        .fine(),
    Plate::new([0.0, MID + 0.005, 0.15], [0.05, 0.008, 0.005], [DARK, DARK])
        .cut(0.0)
        .fine(),
];

/// The neck ring: it holds the neck joint and locks round the collar of the suit.
const RING: [Disc; 1] = [Disc::new([0.0, 0.012, 0.0], Vec3::Y, [0.126, 0.024], SHADE).sides(12)];

/// Returns the half width and half depth of the shell at `y` meters above the neck joint, as the
/// loft draws its corners: straight between two of its rings.
pub(super) fn girth(y: f32) -> Vec2 {
    let pair = DOME
        .windows(2)
        .find(|pair| y <= pair[1].y)
        .unwrap_or(&DOME[DOME.len() - 2..]);
    let t = ((y - pair[0].y) / (pair[1].y - pair[0].y)).clamp(0.0, 1.0);
    pair[0].half.lerp(pair[1].half, t)
}

/// Builds the head at the level `detail`.
pub fn head(detail: Detail) -> Soup {
    let mut soup = Soup::default();
    let rim = |span: usize, _| if span == 0 { SHADE } else { SHELL };
    loft(&mut soup, &DOME, detail.ring(Ring::Round(12, ROUND)), rim);
    plates(&mut soup, &PLATES, detail);
    discs(&mut soup, &RING, detail);
    soup
}

/// Builds the lens of the helmet lamp, white, in the frame of the head.
pub fn lens() -> Soup {
    let mut soup = Soup::default();
    discs(&mut soup, &[LENS], Detail::Near);
    soup
}
