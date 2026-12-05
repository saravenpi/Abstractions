//! A climb from the ground to 3 km in the ship, at 100 m/s, nose on the horizon and a little down: a shot every
//! 50 m and a line of the camera passes, so black tiles, holes and colour flashes while the near chunks hand over
//! to the coarse ground can be found on the frames. It seats the robot in the ship by itself, from wherever the
//! stage before left it: run it alone with `PROBE_STAGES=climb`.

use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::pbr::ScreenSpaceAmbientOcclusion;

use abstractions::render::GameCamera;

use super::*;

/// Height in metres over the sea the climb starts at.
const START: f64 = 20.0;

/// Metres climbed each frame: 100 m/s at the flight pace of a tenth of a second.
const STEP: f64 = 10.0;

/// Height in metres over the sea the climb ends at.
const TOP: f64 = 3000.0;

/// Frames between two shots: one every 50 m.
const EVERY: u32 = 5;

/// Frames the ship is held at the start for the ground under it to settle.
const SETTLE: u32 = 120;

/// Radians the nose is held under the horizon.
const PITCH: f64 = 0.35;

/// Returns the camera passes as a short word: `ao` for ambient occlusion, `pre` for the depth prepass.
fn passes(world: &mut World) -> String {
    let mut cameras = world
        .query_filtered::<(Has<ScreenSpaceAmbientOcclusion>, Has<DepthPrepass>), With<GameCamera>>(
        );
    let Some((ao, pre)) = cameras.iter(world).next() else {
        return "none".into();
    };
    format!(
        "{}{}",
        if ao { "ao+" } else { "" },
        if pre { "pre" } else { "-" }
    )
}

/// Seats the robot, then climbs the ship from [`START`] to [`TOP`] over the player, shooting every
/// [`EVERY`] frames.
pub fn climb(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    let Some(frame) = card_ready(world, notes, frame, true) else {
        return card_wait(frame);
    };
    let at = player_at(world);
    let up = at.normalize();
    let east = up.cross(DVec3::Y).normalize_or(DVec3::X);
    if frame == 1 {
        world.resource_mut::<abstractions::screens::HideHud>().0 = true;
        pace(world, FLIGHT);
    }
    let rise = f64::from(frame.saturating_sub(SETTLE)) * STEP;
    let high = START + rise;
    if high > TOP {
        return Act::Next;
    }
    hover(world, up, high, (east, PITCH));
    if frame >= SETTLE && (frame - SETTLE).is_multiple_of(EVERY) {
        let clearance = world.resource::<ShipTelemetry>().altitude_ground;
        eprintln!(
            "PROBE climb {high:.0} m over the sea, {clearance:.0} m clear, passes {}",
            passes(world)
        );
        shot(world, &format!("climb-{high:05.0}m"));
    }
    Act::Wait
}
