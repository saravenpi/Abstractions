//! The built guns of frame and plate: the burst carbine, the charge beam and the launcher.

use super::super::mesh::Piece;
use super::{ACCENT, BRASS, FRAME, IRON, METAL, PLATE};

/// A burst carbine: a bevelled dark stock with light side plates and a butt pad, a bevelled frame
/// under a light plate, a curved magazine of two stepped parts with a light base, a fore grip, a
/// slanted pistol grip, a trigger in an open guard, a charging handle on the right, a shrouded
/// barrel with a flash hider, a top rail with a rear sight, a front post and an accent stripe.
#[rustfmt::skip]
pub(in super::super) const CARBINE: &[Piece] = &[
    Piece::Bar([-0.022, -0.07, 0.08], [0.022, 0.02, 0.3], 0.012, FRAME),
    Piece::Box([-0.024, 0.0, 0.1], [0.024, 0.03, 0.26], PLATE),
    Piece::Box([-0.024, -0.075, 0.295], [0.024, 0.024, 0.31], IRON),
    Piece::Bar([-0.028, -0.03, -0.22], [0.028, 0.055, 0.1], 0.01, FRAME),
    Piece::Bar([-0.03, 0.0, -0.18], [0.03, 0.045, 0.04], 0.006, PLATE),
    Piece::Bar([-0.016, -0.12, -0.06], [0.016, -0.03, 0.0], 0.004, IRON),
    Piece::Bar([-0.016, -0.168, -0.076], [0.016, -0.115, -0.016], 0.004, IRON),
    Piece::Box([-0.018, -0.176, -0.078], [0.018, -0.166, -0.014], PLATE),
    Piece::Bar([-0.012, -0.09, -0.21], [0.012, -0.03, -0.11], 0.004, FRAME),
    Piece::Prism([0.0, -0.125, 0.075], [0.0, -0.03, 0.045], [0.018, 0.016], 6, FRAME),
    Piece::Box([-0.004, -0.08, 0.004], [0.004, -0.072, 0.04], FRAME),
    Piece::Box([-0.0025, -0.07, 0.01], [0.0025, -0.03, 0.017], IRON),
    Piece::Box([0.028, 0.03, 0.0], [0.045, 0.042, 0.02], IRON),
    Piece::Prism([0.0, 0.02, -0.22], [0.0, 0.02, -0.34], [0.024, 0.022], 6, METAL),
    Piece::Prism([0.0, 0.02, -0.34], [0.0, 0.02, -0.425], [0.012, 0.012], 8, IRON),
    Piece::Prism([0.0, 0.02, -0.425], [0.0, 0.02, -0.44], [0.016, 0.016], 6, FRAME),
    Piece::Box([-0.031, 0.046, -0.18], [0.031, 0.055, -0.12], ACCENT),
    Piece::Box([-0.008, 0.055, -0.2], [0.008, 0.068, 0.06], IRON),
    Piece::Box([-0.01, 0.068, 0.03], [0.01, 0.085, 0.05], IRON),
    Piece::Box([-0.003, 0.04, -0.33], [0.003, 0.062, -0.32], IRON),
];

/// A charge beam: a bevelled plated body over a dark stock, a cell housing in the barrel's colour,
/// a slanted grip with a trigger in a guard, a long emitter ringed by three brass coils over a fore
/// grip, a sight on top and a focusing crystal at the tip.
#[rustfmt::skip]
pub(in super::super) const BEAM: &[Piece] = &[
    Piece::Bar([-0.024, -0.08, 0.12], [0.024, 0.02, 0.36], 0.012, FRAME),
    Piece::Bar([-0.03, -0.04, -0.16], [0.03, 0.06, 0.14], 0.012, PLATE),
    Piece::Prism([0.0, -0.135, 0.07], [0.0, -0.04, 0.04], [0.017, 0.015], 6, FRAME),
    Piece::Box([-0.004, -0.09, -0.005], [0.004, -0.082, 0.03], FRAME),
    Piece::Box([-0.0025, -0.082, 0.004], [0.0025, -0.04, 0.011], IRON),
    Piece::Bar([-0.014, -0.1, -0.25], [0.014, 0.0, -0.11], 0.005, FRAME),
    Piece::Bar([-0.034, -0.02, -0.02], [0.034, 0.04, 0.08], 0.008, METAL),
    Piece::Prism([0.0, 0.02, -0.16], [0.0, 0.02, -0.52], [0.014, 0.014], 8, IRON),
    Piece::Prism([0.0, 0.02, -0.2], [0.0, 0.02, -0.23], [0.03, 0.03], 8, BRASS),
    Piece::Prism([0.0, 0.02, -0.3], [0.0, 0.02, -0.33], [0.03, 0.03], 8, BRASS),
    Piece::Prism([0.0, 0.02, -0.4], [0.0, 0.02, -0.43], [0.03, 0.03], 8, BRASS),
    Piece::Prism([0.0, 0.02, -0.52], [0.0, 0.02, -0.58], [0.02, 0.002], 6, METAL),
    Piece::Box([-0.008, 0.06, -0.06], [0.008, 0.078, 0.04], IRON),
];

/// A launcher: a fat tube in the barrel's metal, a flared dark back, an accent ring at the mouth,
/// two bevelled grips with a trigger in a guard, a light top plate and a raised iron sight.
#[rustfmt::skip]
pub(in super::super) const LAUNCHER: &[Piece] = &[
    Piece::Prism([0.0, 0.05, 0.3], [0.0, 0.05, -0.44], [0.045, 0.045], 10, METAL),
    Piece::Prism([0.0, 0.05, 0.3], [0.0, 0.05, 0.36], [0.045, 0.058], 10, FRAME),
    Piece::Prism([0.0, 0.05, -0.44], [0.0, 0.05, -0.47], [0.052, 0.052], 10, ACCENT),
    Piece::Bar([-0.015, -0.09, 0.0], [0.015, 0.01, 0.05], 0.006, FRAME),
    Piece::Box([-0.004, -0.06, -0.04], [0.004, -0.052, 0.0], FRAME),
    Piece::Box([-0.0025, -0.052, -0.025], [0.0025, 0.005, -0.018], IRON),
    Piece::Bar([-0.014, -0.08, -0.15], [0.014, 0.01, -0.11], 0.006, FRAME),
    Piece::Bar([-0.03, 0.09, -0.1], [0.03, 0.1, 0.15], 0.004, PLATE),
    Piece::Box([-0.006, 0.095, -0.05], [0.006, 0.13, -0.03], IRON),
    Piece::Box([-0.012, 0.125, -0.05], [0.012, 0.135, -0.03], IRON),
];
