//! The colours of the base, in sRGB: light brushed metal, a few dark parts and one warm accent.

use super::soup::Rgb;

/// Light metal of the walls of the habitat and of the canopy.
pub const HULL: Rgb = [0.8, 0.82, 0.84];

/// Slightly darker metal of the bevels.
pub const BEVEL: Rgb = [0.66, 0.69, 0.72];

/// Metal of the end frames, the roof fittings and the bench.
pub const TRIM: Rgb = [0.56, 0.6, 0.65];

/// Pale metal of the door leaf.
pub const HATCH: Rgb = [0.88, 0.89, 0.9];

/// Dark metal of legs, seams, masts and cables.
pub const DARK: Rgb = [0.17, 0.18, 0.21];

/// Dark glassy blue of the canopy top and the charging cradles.
pub const PANEL: Rgb = [0.1, 0.14, 0.22];

/// Warm accent of the storage crate.
pub const CRATE: Rgb = [0.8, 0.47, 0.18];

/// Grey of the landing pad and the path slabs.
pub const DECK: Rgb = [0.36, 0.38, 0.41];

/// Lighter grey of the centre mark of the pad.
pub const MARK: Rgb = [0.55, 0.57, 0.6];

/// Pale yellow of the edge markings of the pad and of the guide lines on the floor of the habitat.
pub const EDGE: Rgb = [0.9, 0.8, 0.4];

/// Dark grey of the floor of the habitat.
pub const FLOOR: Rgb = [0.3, 0.32, 0.35];

/// Deep blue of the cells of a solar panel.
pub const SOLAR: Rgb = [0.07, 0.11, 0.3];

/// Off-white of the storage tanks.
pub const TANK: Rgb = [0.86, 0.87, 0.85];

/// Yellow of the hazard marks around the door and the repair cradle.
pub const HAZARD: Rgb = [0.92, 0.72, 0.12];

/// Rust red of the cushions.
pub const SEAT: Rgb = [0.6, 0.22, 0.14];

/// Pale wood of the top of the workbench.
pub const WOOD: Rgb = [0.56, 0.4, 0.22];

/// Green of the leaves of the plants of the habitat.
pub const LEAF: Rgb = [0.3, 0.55, 0.22];

/// Dark brown of the soil of the planters.
pub const SOIL: Rgb = [0.28, 0.19, 0.12];

/// Muted blue grey of the blankets and the rugs.
pub const CLOTH: Rgb = [0.36, 0.42, 0.5];
