//! The words of the mining laser on the instruments and its hint on the prompt line: what it mines and how far, how long the
//! coolant loop bears it, and why it does not fire. The row is in `WARN` only for a real limit: the
//! laser cut out for heat, or the reactor does not give its power. Every reading fits the 23
//! characters of the widest row of the readout, "66.7 x light speed warp".

use bevy::prelude::*;

use super::cruise::clock;
use super::prompt::Cue;
use crate::craft::fit::reach;
use crate::settings::Keymap;
use crate::ship::cargo::laser::{Laser, Rig, left};
use crate::ui::theme;
use crate::ui::units::{distance, fixed, power};
use crate::world::Liquid;

/// Kelvin over its working temperature under which the loop is said to be cool.
const COOL: f32 = 0.5;

/// Seconds the loop still bears the laser under which the reading says when it stops instead of
/// how far the beam goes.
const LAST: f32 = 60.0;

/// Returns the words of a laser firing: what it mines and how far, or how long the loop still
/// bears it in its last minute, what a sea does to the beam, or that its target is out of reach.
fn firing(laser: &Laser, rig: &Rig) -> String {
    let lens = laser.lens;
    let rate = fixed(f64::from(lens.rate) * 60.0, 1);
    let sea = lens.beam.and_then(|beam| beam.sea);
    let range = lens
        .beam
        .map(|beam| distance(f64::from(beam.from.distance(beam.to))));
    let last = left(laser.warm, rig.firing).filter(|seconds| *seconds < LAST);
    match (sea, last, range) {
        (Some(sea), _, _) if sea == Liquid::WATER => format!("boils {rate} kg/min sea"),
        (Some(_), _, _) => "the sea takes the beam".to_string(),
        (None, _, _) if lens.rate <= 0.0 => format!("no rock in {}", distance(f64::from(reach()))),
        (None, Some(seconds), _) => format!("{rate} kg/min, {} left", clock(f64::from(seconds))),
        (None, None, Some(range)) => format!("{rate} kg/min at {range}"),
        (None, None, None) => format!("{rate} kg/min"),
    }
}

/// Returns the words of the laser of `rig` in the state `laser`, or nothing when no laser is fitted
/// and the loop is cool.
pub fn words(laser: &Laser, rig: &Rig) -> Option<String> {
    let warm = fixed(f64::from(laser.warm), 0);
    if laser.cut {
        return Some(format!("too hot: {warm} K over"));
    }
    if rig.lasers > 0 && rig.short > 0.0 {
        return Some(format!("reactor {} short", power(f64::from(rig.short))));
    }
    if laser.held.is_some() && laser.firing {
        return Some("this ground stays whole".to_string());
    }
    if laser.firing {
        return Some(firing(laser, rig));
    }
    match (laser.warm > COOL, rig.lasers > 0) {
        (true, _) => Some(format!("cooling, {warm} K over")),
        (false, true) => Some("ready".to_string()),
        (false, false) => None,
    }
}

/// Returns the colour of the words of the laser: `WARN` while it cannot fire for heat or power.
pub fn tone(laser: &Laser, rig: &Rig) -> Color {
    let limit = laser.cut || (rig.lasers > 0 && rig.short > 0.0);
    [theme::TEXT, theme::WARN][usize::from(limit)]
}

/// Returns the hint of the mining laser for the pilot of a ship with `lasers` of them fitted: hold
/// the fire key of `keys`. Nothing with no laser, or for anyone who does not fly the ship.
pub fn laser_line(lasers: u8, flying: bool, keys: &Keymap) -> Option<(Cue, String)> {
    let words = "Fire laser (hold)".to_string();
    (lasers > 0 && flying).then(|| (Cue::Key(keys.ship.fire), words))
}
