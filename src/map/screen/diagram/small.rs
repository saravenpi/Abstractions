//! Asteroid belts and comets drawn on the system diagram in [`super::system`]'s ranked ring
//! coordinates so belts sit between their bounding planet orbits and comets show their current
//! bearing and anti-solar tail. The lanes they are drawn from are made in [`super::lanes`].

use std::f32::consts::{FRAC_PI_3, TAU};

use bevy::prelude::*;

use super::lanes::Lane;
use super::system::{RIM, STAR_ROOM, ring};
use crate::computer::spot;
use crate::ui::theme;
use crate::universe::belts::{Family, Swarm};

/// Diameter in pixels of a rock grain representing an asteroid belt swarm.
const GRAIN_SIZE: f32 = 2.5;

/// Linear colour of asteroid belt dots on the chart.
const BELT_COLOR: Color = Color::srgba(0.76, 0.72, 0.64, 0.42);

/// Diameter in pixels of a comet nucleus marker.
pub const COMET_SIZE: f32 = 5.0;

/// Diameter in pixels of the halo round a comet that is lit by the pointer or the selection.
const COMET_HALO: f32 = 14.0;

/// Thickness in pixels of a comet's anti-solar tail tick.
const TAIL_THICK: f32 = 1.5;

/// Colour of a dormant comet tail tick.
const TAIL_COLOR: Color = Color::srgba(0.65, 0.85, 1.0, 0.45);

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

/// Spawns one asteroid belt band of `count` speckled grains between the chart radii `lo` and
/// `hi`, keeping deterministic spacing via the golden angle.
fn band(sheet: &mut ChildSpawnerCommands, (lo, hi): (f32, f32), count: usize, color: Color) {
    let golden = 2.399_963_2_f32;
    for k in 0..count {
        let share = (k as f32 + 0.5) / count as f32;
        let radius = lo + (hi - lo) * share;
        let angle = (k as f32) * golden;
        let (sin, cos) = angle.sin_cos();
        dot(sheet, Vec2::new(cos, sin) * radius, GRAIN_SIZE, color);
    }
}

/// Spawns clustered grains for resonant swarms such as Trojans or Hildas around `radius`.
fn cluster(
    sheet: &mut ChildSpawnerCommands,
    (radius, centres, per): (f32, &[f32], usize),
    color: Color,
) {
    let spread = 0.022_f32;
    for &base in centres {
        for k in 0..per {
            let t = (k as f32 + 0.5) / per as f32 - 0.5;
            let angle = base + t * 0.24;
            let r = (radius + ((k % 3) as f32 - 1.0) * 0.5 * spread).clamp(STAR_ROOM, 0.95);
            let (sin, cos) = angle.sin_cos();
            dot(sheet, Vec2::new(cos, sin) * r, GRAIN_SIZE, color);
        }
    }
}

/// Spawns the grains of one belt lane `lane` with its `swarm`, lit when `lit`.
fn belt(sheet: &mut ChildSpawnerCommands, (lane, swarm): (&Lane, &Swarm), lit: bool) {
    let color = [BELT_COLOR, theme::TEXT_2][usize::from(lit)];
    let (lo, hi) = lane.radii;
    match swarm.family {
        Family::Main | Family::Cold => band(sheet, (lo, hi), 48, color),
        Family::Trojans => {
            let lead = swarm.lead as f32;
            let centres = [lead + FRAC_PI_3, lead - FRAC_PI_3];
            cluster(sheet, (0.5 * (lo + hi), &centres, 8), color);
        }
        Family::Hildas => {
            let step = TAU / 18.0;
            let angles: Vec<f32> = (0..18).map(|i| i as f32 * step).collect();
            cluster(sheet, (0.5 * (lo + hi), &angles, 1), color);
        }
    }
}

/// Spawns one comet lane `lane` with its anti-solar tail tick, haloed when `lit`.
fn comet(sheet: &mut ChildSpawnerCommands, lane: &Lane, lit: bool) {
    if lit {
        dot(sheet, lane.at, COMET_HALO, theme::FOCUS);
    }
    let dir = lane.at.try_normalize().unwrap_or(Vec2::X);
    let tail_len = [7.0, 12.0][usize::from(lane.active)];
    let ui_dir = Vec2::new(dir.x, -dir.y);
    let size = Vec2::new(tail_len, TAIL_THICK);
    let corner = ui_dir * (0.5 * tail_len) - 0.5 * size;
    let turn = UiTransform::from_rotation(Rot2::radians(ui_dir.y.atan2(ui_dir.x)));
    sheet.spawn((
        spot(lane.at, corner, size),
        turn,
        BackgroundColor(TAIL_COLOR),
    ));
    let alpha = [0.55, 0.90][usize::from(lane.active)];
    dot(
        sheet,
        lane.at,
        COMET_SIZE,
        Color::srgba(0.72, 0.88, 1.0, alpha),
    );
}

/// Draws every belt and comet of `lanes` onto `sheet`. The lanes whose index is in `lit`, the
/// one selected and the one under the pointer, are lit.
pub fn draw(sheet: &mut ChildSpawnerCommands, lanes: &[Lane], lit: [Option<usize>; 2]) {
    for (index, lane) in lanes.iter().enumerate() {
        let on = lit.contains(&Some(index));
        match &lane.swarm {
            Some(swarm) => belt(sheet, (lane, swarm), on),
            None => comet(sheet, lane, on),
        }
    }
}

#[cfg(test)]
#[path = "small_tests.rs"]
mod tests;
