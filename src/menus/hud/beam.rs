//! The words of the mining laser on the instruments: what it mines and how far, how long the
//! coolant loop bears it, and why it does not fire. The row is in `WARN` only for a real limit: the
//! laser cut out for heat, or the reactor does not give its power.

use bevy::prelude::*;

use super::cruise::clock;
use crate::craft::fit::reach;
use crate::ship::cargo::laser::{Laser, Rig, left};
use crate::ui::theme;
use crate::ui::units::{distance, fixed, power};

/// Kelvin over its working temperature under which the loop is said to be cool.
const COOL: f32 = 0.5;

/// Returns the words of a laser firing: what it mines and how far, or that its target is out of
/// reach, then how long the loop bears it when it warms.
fn firing(laser: &Laser, rig: &Rig) -> String {
    let lens = laser.lens;
    let range = lens
        .beam
        .map(|beam| distance(f64::from(beam.from.distance(beam.to))));
    let work = match (lens.rate > 0.0, range) {
        (true, Some(range)) => format!(
            "{} kg/min at {range}",
            fixed(f64::from(lens.rate) * 60.0, 1)
        ),
        _ => format!("no rock within {}", distance(f64::from(reach()))),
    };
    match left(laser.warm, rig.firing) {
        Some(seconds) => format!("{work}, stops in {}", clock(f64::from(seconds))),
        None => work,
    }
}

/// Returns the words of the laser of `rig` in the state `laser`, or nothing when no laser is fitted
/// and the loop is cool.
pub fn words(laser: &Laser, rig: &Rig) -> Option<String> {
    let warm = fixed(f64::from(laser.warm), 0);
    if laser.cut {
        return Some(format!("too hot, cooling: {warm} K over"));
    }
    if rig.lasers > 0 && rig.short > 0.0 {
        return Some(format!("reactor {} short", power(f64::from(rig.short))));
    }
    if let Some(held) = laser.held.filter(|_| laser.firing) {
        return Some(held.to_string());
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
