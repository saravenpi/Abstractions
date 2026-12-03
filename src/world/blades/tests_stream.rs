//! Tests of the streaming of the bands of blades: a walker never sees bare ground near it, the far grass keeps
//! up with a walker and a glider, and a camera that lands on new ground sees the whole field within a second.

use std::collections::HashMap;

use bevy::prelude::*;

use super::fade::reach;
use super::tiles::{Eye, Meadow, Spot, Tile, fits, load};
use super::tune::{Density, END, FLIGHTS, LANDS};
use crate::settings::GrassDensity;

/// Frames a band takes from its start to its landing: two frames, though its pool builds it in a few ms.
const LATE: u32 = 2;

/// Frames per second of the walk: the 30 of a loaded Apple M2.
const FPS: f32 = 30.0;

/// Metres from the camera within which every band whose blades stand must be held.
const NEAR: f32 = 25.0;

/// Metres from the camera within which the far grass is checked: ten metres inside the farthest band, so a
/// band that comes into reach has a third of a second to land at the speed of a glide.
const FAR: f32 = 40.0;

/// Most bands of the 257 whose blades stand within [`FAR`] that may be missing at once under a glider: a tenth.
const GLIDE_GAP: usize = 25;

/// The density of the densest step of the setting, which builds the most bands.
const HIGH: Density = Density::of(GrassDensity::High);

/// Runs one frame of the meadow for a camera at `eye` the way `tend` does: lists the bands wanted, lands the
/// bands done, at most [`LANDS`] blades a frame, each [`LATE`] frames after its start, then starts the bands of
/// the list that are due.
fn frame(
    meadow: &mut Meadow,
    eye: Eye,
    building: &mut HashMap<Spot, u32>,
    now: u32,
) -> Vec<(f32, Spot)> {
    let (mut wanted, mut gone) = (Vec::new(), Vec::new());
    meadow.plan(eye, &mut wanted, &mut gone);
    building
        .retain(|spot, _| wanted.iter().any(|w| w.1 == *spot) || meadow.tiles.contains_key(spot));
    let mut done: Vec<Spot> = building
        .iter()
        .filter(|(_, at)| **at + LATE <= now)
        .map(|(s, _)| *s)
        .collect();
    done.sort_by_key(|(key, band)| (key.x, key.y, *band));
    let mut landed = 0;
    for spot in done {
        if !fits(landed, spot.1, LANDS) {
            break;
        }
        landed += load(spot.1);
        building.remove(&spot);
        let tile = Tile {
            entity: None,
            stale: false,
        };
        meadow.tiles.insert(spot, tile);
    }
    start(meadow, &wanted, building, now);
    wanted
}

/// Starts the bands of `wanted` that are due and not in `building`, at most [`LANDS`] blades a frame and
/// [`FLIGHTS`] at once, as `fly` does.
fn start(meadow: &Meadow, wanted: &[(f32, Spot)], building: &mut HashMap<Spot, u32>, now: u32) {
    let mut started = 0;
    let mut flying: usize = building.keys().map(|(_, band)| load(*band)).sum();
    for &(_, spot) in wanted {
        if building.contains_key(&spot) || !meadow.due(spot) {
            continue;
        }
        if !fits(started, spot.1, LANDS) || !fits(flying, spot.1, FLIGHTS) {
            break;
        }
        started += load(spot.1);
        flying += load(spot.1);
        building.insert(spot, now);
    }
}

/// Returns, for a camera that stands `fill` frames and then walks `seconds` at `speed` metres per second, the
/// most bands whose blades stand within `near` metres that are missing at a frame of the walk, and the first
/// frame from the start with none missing.
fn walk(speed: f32, (fill, seconds): (u32, f32), near: f32) -> (usize, Option<u32>) {
    let (mut meadow, mut building) = (Meadow::default(), HashMap::new());
    let ahead = Vec2::from_angle(0.3);
    let (mut worst, mut whole) = (0, None);
    for now in 0..fill + (seconds * FPS) as u32 {
        let walked = now.saturating_sub(fill) as f32 / FPS * speed;
        let camera = Eye::new(Vec2::new(5.0, 3.0) + ahead * walked, 1.7, HIGH);
        let wanted = frame(&mut meadow, camera, &mut building, now);
        let standing = |band: usize| reach(band, camera.density).unwrap_or(0.0);
        let bare = wanted
            .iter()
            .filter(|(away, (_, band))| *away < near && *away < standing(*band));
        let missing = bare
            .filter(|(_, spot)| !meadow.tiles.contains_key(spot))
            .count();
        worst = worst.max(missing * usize::from(now >= fill));
        whole = whole.or((missing == 0).then_some(now));
    }
    (worst, whole)
}

/// At a walk of 6 m/s, and at the 8.5 m/s of a sprint, every band within 25 m whose blades stand is held at
/// every frame of a minute, after a first fill of six seconds standing.
#[test]
fn a_walker_never_sees_bare_ground() {
    for speed in [6.0, 8.5] {
        let (missing, _) = walk(speed, ((6.0 * FPS) as u32, 60.0), NEAR);
        assert_eq!(
            missing, 0,
            "{missing} bands missing near a walker at {speed} m/s"
        );
    }
}

/// At a walk and at a sprint, every band within 40 m whose blades stand is held at every frame of a minute: the
/// far grass keeps up with the near.
#[test]
fn a_walker_sees_the_far_grass() {
    for speed in [6.0, 8.5] {
        let (missing, _) = walk(speed, ((6.0 * FPS) as u32, 60.0), FAR);
        assert_eq!(
            missing, 0,
            "{missing} far bands missing for a walker at {speed} m/s"
        );
    }
}

/// A camera that lands on bare ground, from a respawn or out of the ship, holds every band whose blades stand
/// to the end of the grass within one second.
#[test]
fn a_landing_fills_the_field_within_a_second() {
    let (_, whole) = walk(0.0, (0, 10.0), END);
    let second = FPS as u32;
    assert!(
        whole.is_some_and(|frame| frame <= second),
        "the field is whole at frame {whole:?}, not by {second}"
    );
}

/// A glider skimming the ground at 30 m/s for twenty seconds never misses more than a tenth of the bands whose
/// blades stand within 40 m.
#[test]
fn a_glider_keeps_the_far_grass() {
    let (missing, _) = walk(30.0, ((6.0 * FPS) as u32, 20.0), FAR);
    assert!(
        missing <= GLIDE_GAP,
        "{missing} far bands missing under a glider"
    );
}
