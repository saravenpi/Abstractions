//! The devices: a hand flashlight and a lead cell.

use super::super::{Ink, Part, Skin, Tri, Turn};
use super::drawn;
use super::plane::up;
use crate::craft::matter::Device;

/// Drawn copper.
const COPPER: Ink = Ink::Fixed(Skin::metal([0.72, 0.36, 0.2]));

/// Ground quartz.
const LENS: Ink = Ink::Fixed(Skin::gem([0.86, 0.9, 0.94]));

/// Rubber of the switch and the tail.
const RUBBER: Ink = Ink::Fixed(Skin::matte([0.04, 0.04, 0.045]));

/// The case of a cell.
const CASE: Ink = Ink::Fixed(Skin::matte([0.12, 0.13, 0.12]));

/// Lead of the terminals.
const LEAD: Ink = Ink::Fixed(Skin::metal([0.42, 0.43, 0.46]));

/// A flashlight standing on its tail: a copper tube that flares to its head, a quartz lens on top
/// and a rubber switch on its side.
#[rustfmt::skip]
pub(super) const FLASHLIGHT: &[Part] = &[
    Part::Lathe(
        up([0.0, -0.22, 0.0]),
        &[[0.0, 0.0], [0.004, 0.042], [0.29, 0.042], [0.34, 0.066], [0.4, 0.066], [0.41, 0.058]],
        Turn::soft(16), COPPER,
    ),
    Part::Lathe(up([0.0, 0.188, 0.0]), &[[0.0, 0.058], [0.006, 0.05], [0.008, 0.0]], Turn::soft(16), LENS),
    Part::Lathe(up([0.0, -0.225, 0.0]), &[[0.0, 0.0], [0.002, 0.036], [0.01, 0.038]], Turn::soft(12), RUBBER),
    Part::Block([0.036, 0.0, -0.016], [0.05, 0.05, 0.016], 0.004, RUBBER),
];

/// A lead cell: a dark case with two lead terminals on its lid.
#[rustfmt::skip]
pub(super) const CELL: &[Part] = &[
    Part::Block([-0.12, -0.14, -0.08], [0.12, 0.12, 0.08], 0.012, CASE),
    Part::Lathe(up([-0.06, 0.12, 0.0]), &[[0.0, 0.026], [0.03, 0.022], [0.034, 0.0]], Turn::round(10), LEAD),
    Part::Lathe(up([0.06, 0.12, 0.0]), &[[0.0, 0.026], [0.03, 0.022], [0.034, 0.0]], Turn::round(10), LEAD),
];

/// Returns the triangles of the device `kind`.
pub fn device(kind: Device) -> Vec<Tri> {
    let parts = match kind {
        Device::Flashlight => FLASHLIGHT,
        Device::Cell => CELL,
    };
    drawn(parts, &[])
}

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 2] = [FLASHLIGHT, CELL];
