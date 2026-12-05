//! The lofted trunk of a skeletal archetype: its stations from `tune`, varied a little from one
//! species to the next.

use super::super::Loft;
use super::super::make::Make;
use super::tune::{LOFT_LINE, LOFT_WIDTH, LOFTS};

/// Returns the lofted trunk of skeletal `archetype`, already wrapped by the archetype count, for the
/// body in `m`, or nothing for an archetype whose trunk stays plain and for the flyer.
///
/// Three factors vary it: its width, how far its back falls under its withers, and how far its belly
/// rises from its chest. They are drawn from a copy of the dice of the body, so the builder that follows
/// draws the same proportions with or without a loft.
pub fn trunk(m: &Make, archetype: u8) -> Option<Loft> {
    let flies = archetype == 3 && m.t.wing.is_some();
    let rows = LOFTS[usize::from(archetype) % LOFTS.len()].filter(|_| !flies)?;
    let mut dice = m.rng;
    let mut vary =
        |spread: f32| dice.range(f64::from(1.0 - spread), f64::from(1.0 + spread)) as f32;
    let (width, fall, rise) = (vary(LOFT_WIDTH), vary(LOFT_LINE), vary(LOFT_LINE));
    let high = rows.iter().map(|r| r[2]).fold(f32::MIN, f32::max);
    let low = rows.iter().map(|r| r[3]).fold(f32::MAX, f32::min);
    let station = |r: &[f32; 5]| {
        let top = high - (high - r[2]) * fall;
        [r[0], r[1] * width, top, low + (r[3] - low) * rise, r[4]]
    };
    let varied: Vec<[f32; 5]> = rows.iter().map(station).collect();
    Some(Loft::of(&varied))
}
