//! Helmet trim: beveled neck collar seal, overhanging V-brow hood, forward-raked mandible
//! guard, dorsal vent spine, chin intake grille and right-temple lamp pod.

use bevy::prelude::*;

use crate::avatar::tune::{ACCENT, DARK, SHADE, SHELL};
use crate::skin::{Detail, Disc, Plate, Rgb, Ring, Section, Soup, loft, plates};

/// Middle of the housing of the helmet lamp on the right temple, and its half extents, in meters.
const LAMP: ([f32; 3], [f32; 3]) = ([0.174, 0.25, -0.03], [0.018, 0.02, 0.035]);

/// The lens of the helmet lamp, on the front of its housing. It glows, so it is a mesh of its own.
pub(super) const LENS: Disc = Disc::new(
    [LAMP.0[0], LAMP.0[1], LAMP.0[2] - LAMP.1[2] - 0.001],
    Vec3::Z,
    [0.012, 0.004],
    [1.0, 1.0, 1.0],
);

/// Number of triangles of the lens: its side and its two lids.
#[cfg(test)]
pub const LENS_TRIANGLES: usize = 4 * LENS.sides as usize;

/// Beveled neck collar sections from below the joint up into the cranial shell.
const COLLAR: [Section; 3] = [
    Section::new(-0.012, 0.114, 0.110),
    Section::new(0.015, 0.124, 0.120),
    Section::new(0.042, 0.116, 0.112),
];

/// Left-to-center stations of the overhanging V-brow hood: `[top_back, top_front, bot_front, bot_back]`.
const BROW: [[[f32; 3]; 4]; 3] = [
    [
        [-0.132, 0.298, -0.068],
        [-0.132, 0.292, -0.112],
        [-0.132, 0.278, -0.116],
        [-0.132, 0.280, -0.076],
    ],
    [
        [-0.072, 0.308, -0.105],
        [-0.072, 0.298, -0.155],
        [-0.072, 0.272, -0.162],
        [-0.072, 0.276, -0.115],
    ],
    [
        [0.000, 0.305, -0.115],
        [0.000, 0.292, -0.162],
        [0.000, 0.262, -0.1665],
        [0.000, 0.268, -0.125],
    ],
];

/// Left-to-center stations of the forward-raked mandible guard: `[top_back, top_front, bot_front, bot_back]`.
const MANDIBLE: [[[f32; 3]; 4]; 3] = [
    [
        [-0.138, 0.150, -0.045],
        [-0.138, 0.148, -0.088],
        [-0.138, 0.088, -0.092],
        [-0.138, 0.076, -0.045],
    ],
    [
        [-0.068, 0.138, -0.105],
        [-0.068, 0.134, -0.152],
        [-0.068, 0.060, -0.156],
        [-0.068, 0.045, -0.095],
    ],
    [
        [0.000, 0.132, -0.118],
        [0.000, 0.135, -0.161],
        [0.000, 0.052, -0.166],
        [0.000, 0.032, -0.105],
    ],
];

/// Dorsal-to-occipital vent spine stations from crown rear down the occiput.
const SPINE: [[[f32; 3]; 4]; 3] = [
    [
        [-0.015, 0.352, 0.045],
        [0.015, 0.352, 0.045],
        [0.022, 0.312, 0.020],
        [-0.022, 0.312, 0.020],
    ],
    [
        [-0.016, 0.308, 0.148],
        [0.016, 0.308, 0.148],
        [0.026, 0.275, 0.115],
        [-0.026, 0.275, 0.115],
    ],
    [
        [-0.014, 0.205, 0.168],
        [0.014, 0.205, 0.168],
        [0.022, 0.185, 0.135],
        [-0.022, 0.185, 0.135],
    ],
];

/// Right-temple lamp housing and front chin intake grille.
const PLATES: [Plate; 2] = [
    Plate::new(LAMP.0, LAMP.1, [DARK, SHADE]).cut(0.0),
    Plate::new([0.0, 0.088, -0.164], [0.032, 0.014, 0.012], [DARK, DARK])
        .cut(0.0)
        .fine(),
];

/// Lofts a closed four-corner strip through `sections` with `tones` on its four sides and caps.
fn strip(soup: &mut Soup, sections: &[[Vec3; 4]], tones: [Rgb; 4]) {
    let centre = |s: &[Vec3; 4]| (s[0] + s[1] + s[2] + s[3]) * 0.25;
    for pair in sections.windows(2) {
        let middle = (centre(&pair[0]) + centre(&pair[1])) * 0.5;
        for i in 0..4 {
            let j = (i + 1) % 4;
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let out = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25 - middle;
            soup.quad(quad, out, tones[i]);
        }
    }
    let last = sections.len() - 1;
    soup.quad(
        sections[0],
        centre(&sections[0]) - centre(&sections[1]),
        tones[3],
    );
    soup.quad(
        sections[last],
        centre(&sections[last]) - centre(&sections[last - 1]),
        tones[3],
    );
}

/// Expands left-to-center stations into a full left-to-right arch for `detail`.
fn mirrored(half: &[[[f32; 3]; 4]; 3], detail: Detail) -> Vec<[Vec3; 4]> {
    let vecs = |s: [[f32; 3]; 4]| s.map(Vec3::from_array);
    let flip = |s: [[f32; 3]; 4]| s.map(|p| Vec3::new(-p[0], p[1], p[2]));
    match detail {
        Detail::Near => vec![
            vecs(half[0]),
            vecs(half[1]),
            vecs(half[2]),
            flip(half[1]),
            flip(half[0]),
        ],
        Detail::Far => vec![vecs(half[0]), vecs(half[2]), flip(half[0])],
    }
}

/// Adds the collar, brow hood, mandible guard, dorsal spine and lamp pod to `soup`.
pub(super) fn trim(soup: &mut Soup, detail: Detail) {
    let collar_tone = |span: usize, out: Vec3| {
        if span == 0 {
            DARK
        } else if out.x.abs() > 0.92 {
            ACCENT
        } else {
            SHADE
        }
    };
    loft(
        soup,
        &COLLAR,
        detail.ring(Ring::Round(16, 2.0)),
        collar_tone,
    );
    strip(soup, &mirrored(&BROW, detail), [SHELL, SHELL, DARK, SHADE]);
    strip(
        soup,
        &mirrored(&MANDIBLE, detail),
        [SHADE, SHADE, DARK, SHADE],
    );
    if detail.near() {
        let spine = SPINE.map(|s| s.map(Vec3::from_array));
        strip(soup, &spine, [SHADE, SHADE, SHADE, DARK]);
    }
    plates(soup, &PLATES, detail);
}
