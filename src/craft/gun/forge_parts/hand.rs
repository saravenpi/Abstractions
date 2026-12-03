//! The guns of one hand: the flintlock pistol and the recurve bow.

use super::super::mesh::Piece;
use super::{ACCENT, BRASS, IRON, METAL, PLATE, WOOD};

/// A compact single-shot flintlock pistol: a slanted wooden grip with a brass butt cap, a bevelled
/// wooden stock with a brass lock plate and an iron cock, the barrel with its crown and a brass
/// ramrod under it, a front blade and a rear notch, and a trigger in an open brass guard.
#[rustfmt::skip]
pub(in super::super) const PISTOL: &[Piece] = &[
    Piece::Prism([0.0, -0.14, 0.14], [0.0, 0.0, 0.06], [0.024, 0.021], 8, WOOD),
    Piece::Prism([0.0, -0.14, 0.14], [0.0, -0.16, 0.16], [0.028, 0.018], 8, BRASS),
    Piece::Bar([-0.02, -0.02, -0.18], [0.02, 0.025, 0.07], 0.008, WOOD),
    Piece::Bar([-0.024, -0.01, -0.04], [0.024, 0.032, 0.06], 0.005, BRASS),
    Piece::Prism([0.0, 0.035, 0.03], [0.0, 0.032, -0.245], [0.017, 0.013], 8, METAL),
    Piece::Prism([0.0, 0.032, -0.245], [0.0, 0.032, -0.26], [0.016, 0.016], 8, IRON),
    Piece::Prism([0.0, 0.012, -0.17], [0.0, 0.012, -0.25], [0.0045, 0.0045], 6, BRASS),
    Piece::Bar([0.016, 0.015, 0.01], [0.03, 0.065, 0.045], 0.004, IRON),
    Piece::Box([-0.002, 0.048, -0.25], [0.002, 0.058, -0.24], IRON),
    Piece::Box([-0.009, 0.05, 0.0], [-0.004, 0.058, 0.012], IRON),
    Piece::Box([0.004, 0.05, 0.0], [0.009, 0.058, 0.012], IRON),
    Piece::Box([-0.005, -0.056, -0.03], [0.005, -0.048, 0.04], BRASS),
    Piece::Box([-0.005, -0.05, -0.03], [0.005, -0.02, -0.022], BRASS),
    Piece::Box([-0.003, -0.045, 0.0], [0.003, -0.02, 0.008], IRON),
];

/// A recurve bow standing along Y: a wooden riser with a brass rest, two limbs bending back toward
/// the archer with their tips curling forward, accent nocks and a light string behind the grip.
#[rustfmt::skip]
pub(in super::super) const BOW: &[Piece] = &[
    Piece::Bar([-0.022, -0.09, -0.03], [0.022, 0.09, 0.012], 0.008, WOOD),
    Piece::Box([-0.02, 0.0, -0.035], [0.0, 0.01, -0.005], BRASS),
    Piece::Prism([0.0, 0.07, 0.0], [0.0, 0.28, 0.14], [0.02, 0.016], 6, WOOD),
    Piece::Prism([0.0, 0.28, 0.14], [0.0, 0.46, 0.11], [0.016, 0.01], 6, WOOD),
    Piece::Prism([0.0, -0.07, 0.0], [0.0, -0.28, 0.14], [0.02, 0.016], 6, WOOD),
    Piece::Prism([0.0, -0.28, 0.14], [0.0, -0.46, 0.11], [0.016, 0.01], 6, WOOD),
    Piece::Box([-0.01, 0.45, 0.10], [0.01, 0.47, 0.12], ACCENT),
    Piece::Box([-0.01, -0.47, 0.10], [0.01, -0.45, 0.12], ACCENT),
    Piece::Prism([0.0, 0.46, 0.11], [0.0, -0.46, 0.11], [0.002, 0.002], 4, PLATE),
];
