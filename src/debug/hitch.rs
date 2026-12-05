//! The hitch line: a frame over [`HITCH_MS`] writes one warning with its time, the counters of
//! that frame and where the camera was, at most one line every [`HITCH_GAP`] seconds, with the
//! hitches in between counted. It tells what the lag and the flashes the player sees coincide with.

use bevy::prelude::*;

use super::Counters;
use super::tune::{HITCH_GAP, HITCH_MS};
use crate::render::Vantage;

/// Lets a hitch line through at most once every [`HITCH_GAP`] seconds and counts the rest.
#[derive(Debug, Default)]
pub struct Gate {
    /// Seconds since the start the last line was written at.
    last: Option<f64>,
    /// Hitches held back since that line.
    held: u32,
}

impl Gate {
    /// Returns the number of hitches held back since the last line when a line may be written
    /// at `now` seconds, or nothing, counting this one, when it may not.
    pub fn pass(&mut self, now: f64) -> Option<u32> {
        if self.last.is_some_and(|last| now - last < HITCH_GAP) {
            self.held += 1;
            return None;
        }
        self.last = Some(now);
        Some(std::mem::take(&mut self.held))
    }
}

/// Returns the hitch line of a frame of `ms` milliseconds with `counters`, the camera `altitude`
/// in metres and its `speed` in metres a second, and `held` hitches not written before it.
pub fn line(ms: f32, counters: &Counters, (altitude, speed): (f32, f32), held: u32) -> String {
    let Counters {
        meshes,
        chunks,
        swaps,
        passes,
        settings,
    } = *counters;
    format!(
        "hitch {ms:.1} ms: {meshes} new meshes, {chunks} chunks, {swaps} level swaps, \
         {passes} pass switches, {settings} settings applied, altitude {altitude:.0} m, \
         speed {speed:.0} m/s, {held} hitches since the last line"
    )
}

/// Writes the hitch line of a slow frame. It runs on every frame: it measures each one.
pub(super) fn watch(
    time: Res<Time<Real>>,
    counters: Res<Counters>,
    vantage: Option<Res<Vantage>>,
    mut gate: Local<Gate>,
) {
    let ms = time.delta_secs() * 1000.0;
    if ms <= HITCH_MS {
        return;
    }
    let Some(held) = gate.pass(time.elapsed_secs_f64()) else {
        return;
    };
    let seen = vantage.map_or((0.0, 0.0), |at| (at.altitude, at.velocity.length()));
    warn!("{}", line(ms, &counters, seen, held));
}
