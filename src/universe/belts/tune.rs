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

/// Diameters in metres where each size class of the lattice starts. Each class has its own
/// lattice of orbital cells, so a query for large rocks only never visits the small ones. Rocks
/// under 1 km are drawn in space around a point instead, see [`SMALLEST`].
pub const CLASSES: [f64; 3] = [1.0e3, 3.0e3, 3.0e4];

/// Narrowest rock drawn, in metres: rocks from 10 m to 1 km are drawn near a point only, in cubes
/// of space, see `small`. Smaller ones are gravel and dust, outside this model.
pub const SMALLEST: f64 = 10.0;

/// Seconds of one epoch of the small rocks. At its start, each cube of space draws its rocks.
/// Short, so a query looks only a little way back: rocks stray about 10 km/s from the belt's
/// flow, 100,000 km in an epoch.
pub const NEAR_EPOCH: f64 = 1.0e4;

/// Side in metres of a cube of space small rocks are drawn in: 50,000 km, a third of a rock on
/// average in the middle of the Sun's belt.
pub const NEAR_CELL: f64 = 5.0e7;

/// Most reach in metres of a query for small rocks: 200,000 km. A query asked wider finds the
/// small rocks within this reach only.
pub const NEAR_REACH: f64 = 2.0e8;

/// Share the search for small rocks is grown by, past its exact bound, against rounding and the
/// slight differences of the flow across the search.
pub const NEAR_SLACK: f64 = 1.1;

/// Widest rock in metres: 500 km, about Vesta. A wider body is a round dwarf planet.
pub const LARGEST: f64 = 5.0e5;

/// Edges of a belt a giant shapes, as (rock turns, giant turns) while the giant turns: the 4:1
/// resonance inside (2.06 AU in the Sun's belt) and the 2:1 outside (3.28 AU), where the Sun's
/// main belt ends (Kirkwood 1867; DeMeo and Carry 2014, Nature 505, 629).
pub const EDGES: [(f64, f64); 2] = [(4.0, 1.0), (2.0, 1.0)];

/// The Kirkwood gaps inside the belt, as (rock turns, giant turns, half width): the 3:1, 5:2 and
/// 7:3 resonances. The half width is a share of the gap's orbit radius per square root of the
/// giant to star mass ratio, read off the Sun's gaps (about 0.06, 0.03 and 0.02 AU wide with
/// Jupiter's ratio of 9.5e-4).
pub const GAPS: [(f64, f64, f64); 3] = [(3.0, 1.0, 0.39), (5.0, 2.0, 0.2), (7.0, 3.0, 0.13)];

/// Share of the rocks drawn inside a gap that stay there: resonances empty a gap, not to the
/// last rock.
pub const LEAK: f64 = 0.02;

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

/// The resonance the Hildas keep, as (rock turns, giant turns): the 3:2, 3.97 AU in the Sun's
/// system.
pub const HILDA_RESONANCE: (f64, f64) = (3.0, 2.0);

/// Hilda rocks, as a share of the main belt's: a rough figure. About 5,000 Hildas are known, 0.4
/// percent of the known main belt; they lie farther and are darker, so a smaller share of them is
/// found, and one in a hundred is taken here. Not from a survey: replace it when one is cited.
pub const HILDA_SHARE: f64 = 0.01;

/// Rayleigh scales of the eccentricity and inclination in radians of the Hildas: eccentricities
/// of 0.07 to 0.3 and tilts under 20 degrees (Broz and Vokrouhlicky 2008, MNRAS 390, 715).
pub const HILDA: (f64, f64) = (0.13, 0.11);

/// Spread in radians of the resonant angle `3 lambda_giant - 2 lambda - varpi` of the Hildas
/// around 0: it librates by 20 to 40 degrees, which keeps each Hilda's aphelion away from the
/// giant and gathers them in a triangle (Broz and Vokrouhlicky 2008).
pub const HILDA_LIBRATION: f64 = 0.5;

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

/// Share of empty space in carbon-rich, stony and metal rock, as (rubble pile, monolith).
/// Rubble piles: Bennu and Ryugu, carbon-rich, are about 50 percent void (Barnouin et al. 2019,
/// Nature Geoscience 12, 247; Watanabe et al. 2019, Science 364, 268), Itokawa, stony, about 41
/// percent (Fujiwara et al. 2006, Science 312, 1330). Monoliths keep the porosity of their
/// meteorites: about 23 percent for CM chondrites, 8 for ordinary chondrites and under 1 for
/// irons (Consolmagno, Britt and Macke 2008, Chemie der Erde 68, 1). Metal rock is never a
/// rubble pile here, see `kind::structure`.
pub const POROSITY: [(f64, f64); 3] = [(0.5, 0.23), (0.41, 0.08), (0.0, 0.0)];

/// Geometric albedo of carbon-rich, stony and metal rock: C, S and M types.
pub const ALBEDO: [f64; 3] = [0.05, 0.25, 0.15];
