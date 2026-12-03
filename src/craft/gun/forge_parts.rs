//! The parts of the guns: their paints and, for each gun, its boxes and prisms in metres,
//! the gun pointing along -Z with its grip near the origin.

use super::mesh::{Paint, Piece};

/// Wood of stocks, grips and bow limbs.
const WOOD: Paint = Paint::Fixed([0.22, 0.11, 0.05]);

/// Brass of fittings and coils.
const BRASS: Paint = Paint::Fixed([0.68, 0.50, 0.14]);

/// Dark iron parts.
const IRON: Paint = Paint::Fixed([0.18, 0.19, 0.22]);

/// The dark frame under the plates.
const FRAME: Paint = Paint::Fixed([0.10, 0.10, 0.12]);

/// The light armour plates and the bow string.
const PLATE: Paint = Paint::Fixed([0.74, 0.70, 0.62]);

/// The one warm accent.
const ACCENT: Paint = Paint::Fixed([0.85, 0.42, 0.10]);

/// The warmer wood of the rifle.
const RIFLE_WOOD: Paint = Paint::Fixed([0.26, 0.13, 0.06]);

/// The brighter brass of the rifle.
const RIFLE_BRASS: Paint = Paint::Fixed([0.72, 0.54, 0.16]);

/// The crystal of the rifle's sight.
const SIGHT: Paint = Paint::Fixed([0.40, 0.85, 1.00]);

/// The barrel's metal.
const METAL: Paint = Paint::Own(0);

/// A compact single-shot flintlock pistol: a wooden grip with a brass butt cap, a wooden stock with
/// a brass lock plate, the barrel, an iron hammer and a brass trigger guard.
pub(super) const PISTOL: &[Piece] = &[
    Piece::Prism(
        [0.0, -0.14, 0.14],
        [0.0, 0.0, 0.06],
        [0.024, 0.021],
        8,
        WOOD,
    ),
    Piece::Prism(
        [0.0, -0.14, 0.14],
        [0.0, -0.16, 0.16],
        [0.028, 0.018],
        8,
        BRASS,
    ),
    Piece::Box([-0.02, -0.02, -0.18], [0.02, 0.025, 0.07], WOOD),
    Piece::Box([-0.024, -0.01, -0.04], [0.024, 0.032, 0.06], BRASS),
    Piece::Prism(
        [0.0, 0.035, 0.03],
        [0.0, 0.032, -0.26],
        [0.017, 0.014],
        8,
        METAL,
    ),
    Piece::Box([0.016, 0.015, 0.01], [0.030, 0.065, 0.045], IRON),
    Piece::Box([-0.008, -0.052, -0.025], [0.008, -0.015, 0.035], BRASS),
];

/// A long four-round bolt-action rifle: a wooden butt with a brass plate, the stock, a brass
/// receiver, the barrel and its bolt handle, a brass band and a crystal front sight.
pub(super) const RIFLE: &[Piece] = &[
    Piece::Box([-0.022, -0.09, 0.14], [0.022, 0.015, 0.36], RIFLE_WOOD),
    Piece::Box([-0.024, -0.095, 0.35], [0.024, 0.015, 0.375], RIFLE_BRASS),
    Piece::Box([-0.023, -0.032, -0.22], [0.023, 0.028, 0.15], RIFLE_WOOD),
    Piece::Box([-0.021, 0.005, -0.04], [0.021, 0.048, 0.13], RIFLE_BRASS),
    Piece::Prism(
        [0.0, 0.042, 0.08],
        [0.0, 0.040, -0.48],
        [0.019, 0.014],
        8,
        METAL,
    ),
    Piece::Prism(
        [0.02, 0.035, 0.06],
        [0.065, 0.02, 0.07],
        [0.008, 0.010],
        6,
        METAL,
    ),
    Piece::Box([-0.024, -0.025, -0.18], [0.024, 0.056, -0.16], RIFLE_BRASS),
    Piece::Box([-0.007, 0.052, -0.45], [0.007, 0.072, -0.42], SIGHT),
];

/// A double-barrelled shotgun: wooden stock and forend, an iron action, two barrels side by side
/// with a brass rib and an accent bead.
pub(super) const SHOTGUN: &[Piece] = &[
    Piece::Box([-0.024, -0.10, 0.14], [0.024, 0.012, 0.38], WOOD),
    Piece::Box([-0.026, -0.105, 0.37], [0.026, 0.016, 0.39], IRON),
    Piece::Box([-0.03, -0.035, -0.06], [0.03, 0.04, 0.15], IRON),
    Piece::Box([-0.006, -0.07, 0.0], [0.006, -0.035, 0.06], BRASS),
    Piece::Prism(
        [-0.017, 0.045, 0.0],
        [-0.017, 0.045, -0.52],
        [0.016, 0.015],
        8,
        METAL,
    ),
    Piece::Prism(
        [0.017, 0.045, 0.0],
        [0.017, 0.045, -0.52],
        [0.016, 0.015],
        8,
        METAL,
    ),
    Piece::Box([-0.005, 0.058, -0.50], [0.005, 0.066, -0.02], BRASS),
    Piece::Box([-0.028, 0.0, -0.30], [0.028, 0.03, -0.07], WOOD),
    Piece::Box([-0.004, 0.066, -0.515], [0.004, 0.074, -0.505], ACCENT),
];

/// A burst carbine: a dark boxy frame with light side plates, a magazine and a fore grip under it,
/// a shrouded barrel, a top rail and an accent stripe.
pub(super) const CARBINE: &[Piece] = &[
    Piece::Box([-0.022, -0.07, 0.08], [0.022, 0.02, 0.30], FRAME),
    Piece::Box([-0.024, 0.0, 0.10], [0.024, 0.03, 0.26], PLATE),
    Piece::Box([-0.028, -0.03, -0.22], [0.028, 0.055, 0.10], FRAME),
    Piece::Box([-0.03, 0.0, -0.18], [0.03, 0.045, 0.04], PLATE),
    Piece::Box([-0.016, -0.16, -0.06], [0.016, -0.03, 0.0], IRON),
    Piece::Box([-0.012, -0.09, -0.21], [0.012, -0.03, -0.11], FRAME),
    Piece::Box([-0.015, -0.12, 0.03], [0.015, -0.03, 0.07], FRAME),
    Piece::Prism(
        [0.0, 0.02, -0.22],
        [0.0, 0.02, -0.34],
        [0.024, 0.022],
        6,
        METAL,
    ),
    Piece::Prism(
        [0.0, 0.02, -0.34],
        [0.0, 0.02, -0.44],
        [0.012, 0.012],
        8,
        IRON,
    ),
    Piece::Box([-0.031, 0.046, -0.18], [0.031, 0.055, -0.12], ACCENT),
    Piece::Box([-0.008, 0.055, -0.20], [0.008, 0.068, 0.06], IRON),
];

/// A charge beam: a plated body over a dark stock, a cell housing in the barrel's colour, a long
/// emitter ringed by three brass coils over a fore grip, and a focusing crystal at the tip.
pub(super) const BEAM: &[Piece] = &[
    Piece::Box([-0.024, -0.08, 0.12], [0.024, 0.02, 0.36], FRAME),
    Piece::Box([-0.03, -0.04, -0.16], [0.03, 0.06, 0.14], PLATE),
    Piece::Box([-0.015, -0.13, 0.02], [0.015, -0.04, 0.07], FRAME),
    Piece::Box([-0.014, -0.10, -0.25], [0.014, 0.0, -0.11], FRAME),
    Piece::Box([-0.034, -0.02, -0.02], [0.034, 0.04, 0.08], METAL),
    Piece::Prism(
        [0.0, 0.02, -0.16],
        [0.0, 0.02, -0.52],
        [0.014, 0.014],
        8,
        IRON,
    ),
    Piece::Prism(
        [0.0, 0.02, -0.20],
        [0.0, 0.02, -0.23],
        [0.03, 0.03],
        8,
        BRASS,
    ),
    Piece::Prism(
        [0.0, 0.02, -0.30],
        [0.0, 0.02, -0.33],
        [0.03, 0.03],
        8,
        BRASS,
    ),
    Piece::Prism(
        [0.0, 0.02, -0.40],
        [0.0, 0.02, -0.43],
        [0.03, 0.03],
        8,
        BRASS,
    ),
    Piece::Prism(
        [0.0, 0.02, -0.52],
        [0.0, 0.02, -0.58],
        [0.02, 0.002],
        6,
        METAL,
    ),
];

/// A launcher: a fat tube in the barrel's metal, a flared dark back, an accent ring at the mouth,
/// two grips, a light top plate and an iron sight.
pub(super) const LAUNCHER: &[Piece] = &[
    Piece::Prism(
        [0.0, 0.05, 0.30],
        [0.0, 0.05, -0.44],
        [0.045, 0.045],
        10,
        METAL,
    ),
    Piece::Prism(
        [0.0, 0.05, 0.30],
        [0.0, 0.05, 0.36],
        [0.045, 0.058],
        10,
        FRAME,
    ),
    Piece::Prism(
        [0.0, 0.05, -0.44],
        [0.0, 0.05, -0.47],
        [0.052, 0.052],
        10,
        ACCENT,
    ),
    Piece::Box([-0.015, -0.09, 0.0], [0.015, 0.01, 0.05], FRAME),
    Piece::Box([-0.014, -0.08, -0.15], [0.014, 0.01, -0.11], FRAME),
    Piece::Box([-0.03, 0.09, -0.1], [0.03, 0.1, 0.15], PLATE),
    Piece::Box([-0.006, 0.095, -0.05], [0.006, 0.13, -0.03], IRON),
];

/// A recurve bow standing along Y: a wooden riser with a brass rest, two limbs bending back toward
/// the archer with their tips curling forward, accent nocks and a light string behind the grip.
pub(super) const BOW: &[Piece] = &[
    Piece::Box([-0.022, -0.09, -0.03], [0.022, 0.09, 0.012], WOOD),
    Piece::Box([-0.02, 0.0, -0.035], [0.0, 0.01, -0.005], BRASS),
    Piece::Prism([0.0, 0.07, 0.0], [0.0, 0.28, 0.14], [0.02, 0.016], 6, WOOD),
    Piece::Prism([0.0, 0.28, 0.14], [0.0, 0.46, 0.11], [0.016, 0.01], 6, WOOD),
    Piece::Prism(
        [0.0, -0.07, 0.0],
        [0.0, -0.28, 0.14],
        [0.02, 0.016],
        6,
        WOOD,
    ),
    Piece::Prism(
        [0.0, -0.28, 0.14],
        [0.0, -0.46, 0.11],
        [0.016, 0.01],
        6,
        WOOD,
    ),
    Piece::Box([-0.01, 0.45, 0.10], [0.01, 0.47, 0.12], ACCENT),
    Piece::Box([-0.01, -0.47, 0.10], [0.01, -0.45, 0.12], ACCENT),
    Piece::Prism(
        [0.0, 0.46, 0.11],
        [0.0, -0.46, 0.11],
        [0.002, 0.002],
        4,
        PLATE,
    ),
];
