//! Asteroid belts and comets drawn on the system diagram in [`super::system`]'s ranked ring
//! coordinates so belts sit between their bounding planet orbits and comets show their current
//! bearing and anti-solar tail.

use std::f32::consts::{FRAC_PI_3, TAU};

use bevy::prelude::*;

use super::system::{RIM, STAR_ROOM, ring};
use crate::computer::{Board, Tab, Target, flat, spot};
use crate::space::Clock;
use crate::ui::theme;
use crate::universe::belts::Family;
use crate::universe::{Belt, SystemSpec, Universe, comets as comet_orbits};

/// Diameter in pixels of a rock grain representing an asteroid belt swarm.
const GRAIN_SIZE: f32 = 2.5;

/// Linear colour of asteroid belt dots on the chart.
const BELT_COLOR: Color = Color::srgba(0.76, 0.72, 0.64, 0.42);

/// Diameter in pixels of a comet nucleus marker.
const COMET_SIZE: f32 = 5.0;

/// Thickness in pixels of a comet's anti-solar tail tick.
const TAIL_THICK: f32 = 1.5;

/// Colour of a dormant comet tail tick.
const TAIL_COLOR: Color = Color::srgba(0.65, 0.85, 1.0, 0.45);

/// Minimum radial thickness in chart units of a belt band so narrow belts stay legible.
const MIN_BAND: f32 = 0.025;

/// Returns the chart radius from 0 to 1 matching orbital distance `metres` among sorted planet
/// orbital radii `orbits`.
pub fn radial(metres: f64, orbits: &[f64]) -> f32 {
    let count = orbits.len();
    if count == 0 || metres <= 0.0 {
        return 0.5 * (STAR_ROOM + RIM);
    }
    let first = orbits[0];
    if metres <= first {
        let t = (metres / first.max(1.0)) as f32;
        return 0.5 * STAR_ROOM + (ring(0, count) - 0.5 * STAR_ROOM) * t;
    }
    for (rank, pair) in orbits.windows(2).enumerate() {
        if metres <= pair[1] {
            let span = (pair[1] - pair[0]).max(1.0);
            let t = ((metres - pair[0]) / span) as f32;
            return ring(rank, count) + (ring(rank + 1, count) - ring(rank, count)) * t;
        }
    }
    let outer = *orbits.last().unwrap_or(&1.0);
    RIM + (0.95 - RIM) * (1.0 - (outer / metres).min(1.0) as f32)
}

/// Spawns one round marker `width` pixels wide in `color` at chart point `at`.
fn dot(sheet: &mut ChildSpawnerCommands, at: Vec2, width: f32, color: Color) {
    let node = Node {
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..spot(at, Vec2::splat(-0.5 * width), Vec2::splat(width))
    };
    sheet.spawn((node, BackgroundColor(color)));
}

/// Spawns one asteroid belt band of `count` speckled grains between `inner` and `outer` chart
/// radii, keeping deterministic spacing via the golden angle.
fn band(sheet: &mut ChildSpawnerCommands, inner: f32, outer: f32, count: usize) {
    let pad = 0.5 * (MIN_BAND - (outer - inner)).max(0.0);
    let lo = (inner - pad).max(0.5 * STAR_ROOM);
    let hi = (outer + pad).min(0.95);
    let golden = 2.399_963_2_f32;
    for k in 0..count {
        let share = (k as f32 + 0.5) / count as f32;
        let radius = lo + (hi - lo) * share;
        let angle = (k as f32) * golden;
        let (sin, cos) = angle.sin_cos();
        dot(sheet, Vec2::new(cos, sin) * radius, GRAIN_SIZE, BELT_COLOR);
    }
}

/// Spawns clustered grains for resonant swarms such as Trojans or Hildas around `radius`.
fn cluster(sheet: &mut ChildSpawnerCommands, radius: f32, centres: &[f32], per: usize) {
    let spread = 0.022_f32;
    for &base in centres {
        for k in 0..per {
            let t = (k as f32 + 0.5) / per as f32 - 0.5;
            let angle = base + t * 0.24;
            let r = (radius + ((k % 3) as f32 - 1.0) * 0.5 * spread).clamp(STAR_ROOM, 0.95);
            let (sin, cos) = angle.sin_cos();
            dot(sheet, Vec2::new(cos, sin) * r, GRAIN_SIZE, BELT_COLOR);
        }
    }
}

/// Draws every swarm of the asteroid belt of `system` onto `sheet`.
fn belts(sheet: &mut ChildSpawnerCommands, system: &SystemSpec, orbits: &[f64]) {
    for swarm in Belt::of(system).swarms {
        let (r_in, r_out) = (radial(swarm.inner, orbits), radial(swarm.outer, orbits));
        match swarm.family {
            Family::Main | Family::Cold => band(sheet, r_in, r_out, 48),
            Family::Trojans => {
                let lead = swarm.lead as f32;
                cluster(sheet, r_in, &[lead + FRAC_PI_3, lead - FRAC_PI_3], 8);
            }
            Family::Hildas => {
                let step = TAU / 18.0;
                let angles: Vec<f32> = (0..18).map(|i| i as f32 * step).collect();
                cluster(sheet, r_in, &angles, 1);
            }
        }
    }
}

/// Draws every comet of `system` at `now` seconds onto `sheet` with an anti-solar tail tick.
fn comets(sheet: &mut ChildSpawnerCommands, system: &SystemSpec, orbits: &[f64], now: f64) {
    for comet in comet_orbits::of(system) {
        let flat_pos = flat(comet.orbit.position(now));
        let r = radial(f64::from(flat_pos.length()), orbits);
        let dir = flat_pos.try_normalize().unwrap_or(Vec2::X);
        let at = dir * r;
        let active = comet.activity(now) > 0.0;
        let tail_len = [7.0, 12.0][usize::from(active)];
        let ui_dir = Vec2::new(dir.x, -dir.y);
        let size = Vec2::new(tail_len, TAIL_THICK);
        let corner = ui_dir * (0.5 * tail_len) - 0.5 * size;
        let turn = UiTransform::from_rotation(Rot2::radians(ui_dir.y.atan2(ui_dir.x)));
        sheet.spawn((spot(at, corner, size), turn, BackgroundColor(TAIL_COLOR)));
        let alpha = [0.55, 0.90][usize::from(active)];
        dot(sheet, at, COMET_SIZE, Color::srgba(0.72, 0.88, 1.0, alpha));
    }
}

/// Draws asteroid belts and comets of the active star system onto `sheet` when showing the
/// system diagram.
pub fn draw(
    sheet: &mut ChildSpawnerCommands,
    board: &Board,
    universe: Option<&Universe>,
    clock: Option<&Clock>,
) {
    if board.tab != Tab::System {
        return;
    }
    let Some(universe) = universe else {
        return;
    };
    let Some(star) = board.lines.iter().find_map(|line| match line.target {
        Target::Star(id) => Some(id),
        _ => None,
    }) else {
        return;
    };
    let system = universe.system(star);
    let mut orbits: Vec<f64> = system.planets.iter().map(|p| p.orbit_radius).collect();
    orbits.sort_by(f64::total_cmp);
    belts(sheet, &system, &orbits);
    comets(sheet, &system, &orbits, clock.map_or(0.0, |c| c.seconds));
}

#[cfg(test)]
#[path = "small_tests.rs"]
mod tests;
