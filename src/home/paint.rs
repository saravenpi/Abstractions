//! The paints of the base: each an sRGB colour and the finish the hull shader draws it with. The shell
//! is insulated composite cladding on a steel frame, as the modules of Halley VI are, with bare
//! anodised metal at the frames and fittings, dark painted steel for legs and rails, rubber for cables,
//! and few colours: hue marks only what needs it, the hazards, the guide lines and the bands of the tanks.

use bevy::prelude::*;

/// How a surface is made, which sets its pattern, its roughness and whether it is metal: see
/// [`super::tune::FINISHES`] and `hull.wesl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// Insulated composite panels in a grid of seams, each a little different in tone.
    Clad,
    /// Painted sheet metal, plain, its edges worn to the metal.
    Paint,
    /// Bare anodised metal.
    Metal,
    /// Painted floor plates with a raised tread.
    Grate,
    /// Cast slabs of the pad, the path and the plinths.
    Deck,
    /// The cells of a solar panel under their glass.
    Cell,
    /// Rubber of cables and hoses.
    Rubber,
    /// Woven cloth of cushions, blankets and rugs.
    Fabric,
    /// Wood of the bench top.
    Wood,
    /// Leaves of the plants.
    Plant,
    /// Soil of the planters.
    Soil,
}

/// Number of finishes: the `FINISHES` of `hull.wesl`.
#[cfg(test)]
pub const FINISHES: usize = 11;

/// An sRGB colour and the finish it is drawn with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// The sRGB colour, from 0 to 1.
    pub srgb: [f32; 3],
    /// How the surface is made.
    pub finish: Finish,
}

impl Paint {
    /// Returns the paint of sRGB colour `srgb` and finish `finish`.
    pub const fn new(srgb: [f32; 3], finish: Finish) -> Self {
        Self { srgb, finish }
    }

    /// Returns the colour in linear light, opaque.
    pub fn linear(&self) -> [f32; 4] {
        let [r, g, b] = self.srgb;
        LinearRgba::from(Color::srgb(r, g, b)).to_f32_array()
    }

    /// Returns the code the hull shader reads from the second uv set: four times the number of the
    /// finish, plus two on the chamfer of an edge, plus one on a face that looks up.
    pub fn code(&self, edge: bool, up: bool) -> f32 {
        (self.finish as u32 * 4 + u32::from(edge) * 2 + u32::from(up)) as f32
    }
}

/// Off-white cladding of the walls of the habitat and of the canopy.
pub const HULL: Paint = Paint::new([0.76, 0.77, 0.75], Finish::Clad);

/// Paler grey cladding of the walls between the rooms.
pub const BEVEL: Paint = Paint::new([0.64, 0.66, 0.66], Finish::Clad);

/// Anodised metal of the frames, the roof fittings and the bench.
pub const TRIM: Paint = Paint::new([0.58, 0.6, 0.62], Finish::Metal);

/// Pale paint of the door leaf.
pub const HATCH: Paint = Paint::new([0.82, 0.82, 0.8], Finish::Paint);

/// Dark painted steel of legs, rails, masts and seams.
pub const DARK: Paint = Paint::new([0.2, 0.21, 0.22], Finish::Paint);

/// Black rubber of the cables.
pub const CABLE: Paint = Paint::new([0.13, 0.13, 0.13], Finish::Rubber);

/// Dark blue glass of the charging cradles and of the band of the water tank.
pub const PANEL: Paint = Paint::new([0.14, 0.18, 0.26], Finish::Cell);

/// Faded orange of the storage crates.
pub const CRATE: Paint = Paint::new([0.7, 0.42, 0.2], Finish::Paint);

/// Grey of the landing pad and the path slabs.
pub const DECK: Paint = Paint::new([0.42, 0.42, 0.41], Finish::Deck);

/// Lighter grey of the centre mark of the pad.
pub const MARK: Paint = Paint::new([0.6, 0.6, 0.58], Finish::Deck);

/// Pale yellow of the edge markings of the pad and of the guide lines on the floor of the habitat.
pub const EDGE: Paint = Paint::new([0.84, 0.74, 0.38], Finish::Paint);

/// Dark grey tread plates of the floor of the habitat.
pub const FLOOR: Paint = Paint::new([0.3, 0.31, 0.32], Finish::Grate);

/// Deep blue of the cells of a solar panel.
pub const SOLAR: Paint = Paint::new([0.12, 0.15, 0.3], Finish::Cell);

/// Off-white of the storage tanks.
pub const TANK: Paint = Paint::new([0.8, 0.8, 0.77], Finish::Paint);

/// Yellow of the hazard marks around the door and the repair cradle.
pub const HAZARD: Paint = Paint::new([0.86, 0.68, 0.16], Finish::Paint);

/// Rust red of the cushions.
pub const SEAT: Paint = Paint::new([0.5, 0.24, 0.17], Finish::Fabric);

/// Pale wood of the top of the workbench.
pub const WOOD: Paint = Paint::new([0.56, 0.42, 0.26], Finish::Wood);

/// Green of the leaves of the plants of the habitat.
pub const LEAF: Paint = Paint::new([0.3, 0.5, 0.24], Finish::Plant);

/// Dark brown of the soil of the planters.
pub const SOIL: Paint = Paint::new([0.28, 0.2, 0.14], Finish::Soil);

/// Muted blue grey of the blankets and the rugs.
pub const CLOTH: Paint = Paint::new([0.38, 0.42, 0.48], Finish::Fabric);

/// Every paint of the base, for the tests of their ranges.
#[cfg(test)]
pub const ALL: [Paint; 20] = [
    HULL, BEVEL, TRIM, HATCH, DARK, CABLE, PANEL, CRATE, DECK, MARK, EDGE, FLOOR, SOLAR, TANK,
    HAZARD, SEAT, WOOD, LEAF, SOIL, CLOTH,
];
