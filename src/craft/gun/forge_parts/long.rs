//! The long guns of wood and metal: the bolt rifle and the double shotgun.

use super::super::mesh::Piece;
use super::{ACCENT, BRASS, IRON, METAL, RIFLE_BRASS, RIFLE_WOOD, SIGHT, WOOD};

/// A long four-round bolt-action rifle: a bevelled wooden butt with a brass plate and a slanted
/// wrist for the hand, a long fore stock, a brass receiver with its floor plate, the tapered barrel
/// with its crown, the bolt with its knob, a brass band, a rear notch and a crystal front sight,
/// and a trigger in an open brass guard.
#[rustfmt::skip]
pub(in super::super) const RIFLE: &[Piece] = &[
    Piece::Bar([-0.022, -0.09, 0.17], [0.022, 0.015, 0.36], 0.01, RIFLE_WOOD),
    Piece::Bar([-0.024, -0.095, 0.355], [0.024, 0.017, 0.375], 0.008, RIFLE_BRASS),
    Piece::Prism([0.0, -0.075, 0.2], [0.0, -0.005, 0.11], [0.02, 0.018], 8, RIFLE_WOOD),
    Piece::Bar([-0.023, -0.032, -0.3], [0.023, 0.028, 0.12], 0.012, RIFLE_WOOD),
    Piece::Bar([-0.021, 0.005, -0.04], [0.021, 0.05, 0.13], 0.008, RIFLE_BRASS),
    Piece::Box([-0.017, -0.042, -0.03], [0.017, -0.03, 0.015], RIFLE_BRASS),
    Piece::Prism([0.0, 0.042, 0.08], [0.0, 0.04, -0.465], [0.019, 0.013], 8, METAL),
    Piece::Prism([0.0, 0.04, -0.465], [0.0, 0.04, -0.48], [0.016, 0.016], 8, IRON),
    Piece::Prism([0.02, 0.035, 0.06], [0.06, 0.022, 0.07], [0.008, 0.008], 6, METAL),
    Piece::Prism([0.058, 0.022, 0.07], [0.074, 0.017, 0.07], [0.012, 0.012], 6, IRON),
    Piece::Bar([-0.024, -0.025, -0.18], [0.024, 0.056, -0.16], 0.006, RIFLE_BRASS),
    Piece::Box([-0.011, 0.05, 0.0], [-0.004, 0.064, 0.014], IRON),
    Piece::Box([0.004, 0.05, 0.0], [0.011, 0.064, 0.014], IRON),
    Piece::Box([-0.007, 0.052, -0.45], [0.007, 0.072, -0.42], SIGHT),
    Piece::Box([-0.004, -0.062, 0.02], [0.004, -0.054, 0.1], BRASS),
    Piece::Box([-0.004, -0.058, 0.02], [0.004, -0.03, 0.028], BRASS),
    Piece::Box([-0.0025, -0.052, 0.05], [0.0025, -0.03, 0.058], IRON),
];

/// A double-barrelled shotgun: a bevelled wooden stock with an iron butt plate and a slanted
/// wrist, a bevelled iron action with its top lever and hinge pin, two barrels side by side with a
/// brass rib and an accent bead, a wooden fore end, and two triggers in an open brass guard.
#[rustfmt::skip]
pub(in super::super) const SHOTGUN: &[Piece] = &[
    Piece::Bar([-0.024, -0.1, 0.17], [0.024, 0.012, 0.38], 0.01, WOOD),
    Piece::Bar([-0.026, -0.105, 0.37], [0.026, 0.016, 0.39], 0.008, IRON),
    Piece::Prism([0.0, -0.065, 0.2], [0.0, 0.0, 0.11], [0.021, 0.019], 8, WOOD),
    Piece::Bar([-0.03, -0.035, -0.06], [0.03, 0.04, 0.15], 0.01, IRON),
    Piece::Box([-0.004, 0.04, 0.12], [0.012, 0.05, 0.16], IRON),
    Piece::Prism([-0.031, 0.0, -0.05], [0.031, 0.0, -0.05], [0.008, 0.008], 6, IRON),
    Piece::Prism([-0.017, 0.045, 0.0], [-0.017, 0.045, -0.52], [0.016, 0.015], 8, METAL),
    Piece::Prism([0.017, 0.045, 0.0], [0.017, 0.045, -0.52], [0.016, 0.015], 8, METAL),
    Piece::Box([-0.005, 0.058, -0.5], [0.005, 0.066, -0.02], BRASS),
    Piece::Bar([-0.028, 0.0, -0.3], [0.028, 0.03, -0.07], 0.01, WOOD),
    Piece::Box([-0.004, 0.066, -0.515], [0.004, 0.074, -0.505], ACCENT),
    Piece::Box([-0.004, -0.072, 0.0], [0.004, -0.064, 0.08], BRASS),
    Piece::Box([-0.004, -0.068, 0.0], [0.004, -0.035, 0.008], BRASS),
    Piece::Box([-0.0025, -0.062, 0.025], [0.0025, -0.035, 0.032], IRON),
    Piece::Box([-0.0025, -0.062, 0.045], [0.0025, -0.035, 0.052], IRON),
];
