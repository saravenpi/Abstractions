//! The colours of worn things and the plates cut in them: armor in the colour of its mineral,
//! with lighter edges and a trim.

use bevy::prelude::*;

use crate::skin::{Detail, LARGE, Plate, Rgb, Soup, plates};

/// sRGB colour of the emitter trim of a shielded piece: the cyan of the energy shield.
const SHIELD: Rgb = [0.22, 0.85, 1.0];

/// The colours of one armor piece, sRGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tones {
    /// The faces of the plates: the mineral.
    pub face: Rgb,
    /// Their chamfers, a little lighter, so the edges catch the eye.
    pub edge: Rgb,
    /// The trim: the lighter mineral, or the shield cyan on a shielded piece.
    pub trim: Rgb,
}

impl Tones {
    /// Returns the tones of a piece forged from a mineral of linear colour `linear`, `shielded` or not.
    pub fn of(linear: [f32; 3], shielded: bool) -> Self {
        let face = Srgba::from(LinearRgba::rgb(linear[0], linear[1], linear[2]));
        let face = [face.red, face.green, face.blue];
        let edge = face.map(|c| (c * 1.2 + 0.06).min(1.0));
        let trim = if shielded { SHIELD } else { edge };
        Self { face, edge, trim }
    }

    /// Returns a plate at `at` of half extents `half` in the mineral, with a wide chamfer.
    pub(super) fn plate(&self, at: [f32; 3], half: [f32; 3]) -> Plate {
        Plate::new(at, half, [self.face, self.edge]).cut(LARGE)
    }

    /// Returns a plain strip at `at` of half extents `half` in the trim colour.
    pub(super) fn strip(&self, at: [f32; 3], half: [f32; 3]) -> Plate {
        Plate::new(at, half, [self.trim, self.trim]).cut(0.0)
    }
}

/// Returns the plates of `list` as triangles.
pub(super) fn soup(list: &[Plate]) -> Soup {
    let mut soup = Soup::default();
    plates(&mut soup, list, Detail::Near);
    soup
}
