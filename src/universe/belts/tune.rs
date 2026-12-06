//! Tuning values of the belts, each with its unit and where it comes from.

/// Rocks wider than 1 km in a belt that a giant shapes, around a star of one Sun: 1.5 million,
/// the middle of the 1.1 to 1.9 million estimated for the Sun's main belt (Tedesco and Desert
/// 2002, "The Infrared Space Observatory Deep Asteroid Search", AJ 123, 2070).
pub const KM_ROCKS: f64 = 1.5e6;

/// Most a belt holds more or fewer rocks than [`KM_ROCKS`] times the star mass in Suns, as a
/// factor either way, drawn on a log scale: how much a giant emptied the belt varies.
pub const ROCKS_SPREAD: f64 = 3.0;

/// Slope of the cumulative size distribution, `N(>D)` growing as `D^-2.5`: the collisional
/// equilibrium of Dohnanyi 1969, "Collisional model of asteroids and their debris", JGR 74, 2531.
pub const SLOPE: f64 = 2.5;

/// Diameters in metres where each size class starts. Each class has its own lattice of orbital
/// cells, so a query for large rocks only never visits the small ones. Rocks under 1 km are not
/// single bodies here: there are tens of millions of them and they show as the belt's light.
pub const CLASSES: [f64; 3] = [1.0e3, 3.0e3, 3.0e4];

/// Widest rock in metres: 500 km, about Vesta. A wider body is a round dwarf planet.
pub const LARGEST: f64 = 5.0e5;

/// Edges of a belt a giant shapes, as (rock turns, giant turns) while the giant turns: the 4:1
/// resonance inside (2.06 AU in the Sun's belt) and the 5:3 outside (3.70 AU).
pub const EDGES: [(f64, f64); 2] = [(4.0, 1.0), (5.0, 3.0)];

/// The Kirkwood gaps, as (rock turns, giant turns, half width): the 3:1, 5:2, 7:3 and 2:1
/// resonances. The half width is a share of the gap's orbit radius per square root of the
/// giant to star mass ratio, read off the Sun's gaps (about 0.06, 0.03, 0.02 and 0.15 AU wide
/// with Jupiter's ratio of 9.5e-4).
pub const GAPS: [(f64, f64, f64); 4] = [
    (3.0, 1.0, 0.39),
    (5.0, 2.0, 0.2),
    (7.0, 3.0, 0.13),
    (2.0, 1.0, 0.74),
];

/// Share of the rocks drawn inside a gap that stay there: resonances empty a gap, not to the
/// last rock.
pub const LEAK: f64 = 0.02;

/// Density of the rocks beyond the 2:1 gap, as a share of the main belt's: the sparse Cybele
/// group of the Sun's belt.
pub const OUTSKIRT: f64 = 0.1;

/// Width of the band a planet clears around its orbit, `1.3 (m / M)^(2/7)` orbit radii either
/// side: the chaotic zone where resonances overlap (Wisdom 1980, AJ 85, 1122).
pub const CHAOS: (f64, f64) = (1.3, 2.0 / 7.0);

/// Rayleigh scales of the eccentricity and of the inclination in radians of a belt a giant
/// stirred: means of 0.14 and 8 degrees, as in the Sun's belt.
pub const STIRRED: (f64, f64) = (0.11, 0.11);

/// Rayleigh scales of the eccentricity and inclination in radians of the Trojans: Jupiter's
/// keep low eccentricities and wide tilts.
pub const TROJAN: (f64, f64) = (0.05, 0.18);

/// Rayleigh scales of the eccentricity and inclination in radians of a belt no giant stirred:
/// a cold disc of planetesimals.
pub const COLD: (f64, f64) = (0.02, 0.02);

/// Scales at which the Rayleigh draws are cut: past 3 scales lie 1 rock in 90.
pub const CUT: f64 = 3.0;

/// Trojan rocks, as a share of the belt's: Jupiter has about a million Trojans wider than 1 km.
pub const TROJAN_SHARE: f64 = 0.5;

/// Spread in radians of the Trojans around the points 60 degrees ahead of and behind their
/// giant: their tadpole librations reach 15 to 30 degrees.
pub const LIBRATION: f64 = 0.25;

/// Rocks of a belt no giant shaped, as a share of [`KM_ROCKS`]: no giant scattered them away,
/// but most of the disc went into planets.
pub const COLD_SHARE: f64 = 3.0;

/// Outer edge of a belt no giant shaped, in snow line radii: it starts at the snow line.
pub const COLD_SPAN: f64 = 2.0;

/// Mean rocks in one orbital cell: fewer cells to visit against fewer rocks to test.
pub const OCCUPANCY: f64 = 0.25;

/// Finest and coarsest lattice step in radians. The finest keeps every bin count inside its
/// bits of a rock's key.
pub const STEPS: (f64, f64) = (0.03, 0.5);

/// Share of metal rocks, the M types: 5 to 10 percent of the Sun's belt.
pub const METAL_SHARE: f64 = 0.08;

/// Width in snow line radii of the change from stony rocks inside the snow line to carbon-rich
/// ones outside it (DeMeo and Carry 2014, Nature 505, 629).
pub const CARBON_EDGE: f64 = 0.1;

/// Diameters in metres between which a stony or carbon-rich rock is a rubble pile: under 200 m
/// rocks spin faster than gravel can hold (Pravec and Harris 2000), over 100 km collisions never
/// broke them apart.
pub const RUBBLE: (f64, f64) = (200.0, 1.0e5);

/// Grain density in kilograms per cubic metre of carbon-rich, stony and metal rock: CI and CM
/// chondrites, ordinary chondrites and iron meteorites.
pub const GRAIN: [f64; 3] = [2400.0, 3400.0, 7800.0];

/// Share of empty space in a rubble pile (Bennu and Ryugu are about half void) and in a monolith.
pub const POROSITY: (f64, f64) = (0.5, 0.1);

/// Geometric albedo of carbon-rich, stony and metal rock: C, S and M types.
pub const ALBEDO: [f64; 3] = [0.05, 0.25, 0.15];
