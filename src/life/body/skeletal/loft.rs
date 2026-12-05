//! The lofted trunk of a skeletal archetype: its stations from `tune`, varied a little from one
//! species to the next and shaped by how the species eats.

use super::super::Loft;
use super::super::make::Make;
use super::tune::{LEAN, LOFT_FALL, LOFT_LINE, LOFT_WIDTH, LOFTS, TUCK, WAIST, WAISTED};

/// Returns the lofted trunk of skeletal `archetype`, already wrapped by the archetype count, for the
/// body in `m`, or nothing for an archetype whose trunk stays plain and for the flyer.
///
/// Three factors vary it: its width, how far its back falls under its withers, and how far its belly
/// rises from its chest. They are drawn from a copy of the dice of the body, so the builder that follows
/// draws the same proportions with or without a loft. A predator's back falls less (`LOFT_FALL`), and
/// on a four-legged build the guild shapes the waist (`waisted`).
pub fn trunk(m: &Make, archetype: u8) -> Option<Loft> {
    let flies = archetype == 3 && m.t.wing.is_some();
    let rows = LOFTS[usize::from(archetype) % LOFTS.len()].filter(|_| !flies)?;
    let mut dice = m.rng;
    let mut vary =
        |spread: f32| dice.range(f64::from(1.0 - spread), f64::from(1.0 + spread)) as f32;
    let (width, fall, rise) = (vary(LOFT_WIDTH), vary(LOFT_LINE), vary(LOFT_LINE));
    let fall = fall * m.diet(LOFT_FALL);
    let high = rows.iter().map(|r| r[2]).fold(f32::MIN, f32::max);
    let low = rows.iter().map(|r| r[3]).fold(f32::MAX, f32::min);
    let shaped = WAISTED[usize::from(archetype) % WAISTED.len()];
    let waist = (m.diet(TUCK), m.diet(LEAN));
    let station = |r: &[f32; 5]| {
        let top = high - (high - r[2]) * fall;
        let plain = [r[0], r[1] * width, top, low + (r[3] - low) * rise, r[4]];
        if shaped {
            waisted(plain, low, waist)
        } else {
            plain
        }
    };
    let varied: Vec<[f32; 5]> = rows.iter().map(station).collect();
    Some(Loft::of(&varied))
}

/// Returns the station `r` with the waist of a guild: its belly line moved `tuck` of the way up to its
/// back line, or down to the chest line `low` when `tuck` is negative, and its half width narrowed by
/// `lean`, both fully at the waist and fading to nothing a `WAIST.1` away along the trunk.
fn waisted(r: [f32; 5], low: f32, (tuck, lean): (f32, f32)) -> [f32; 5] {
    let near = (1.0 - (r[0] - WAIST.0).abs() / WAIST.1).max(0.0);
    let to = if tuck > 0.0 { r[2] } else { low };
    let bottom = r[3] + (to - r[3]) * tuck.abs() * near;
    [r[0], r[1] * (1.0 - lean * near), r[2], bottom, r[4]]
}
