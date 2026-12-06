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

/// Metres dived each frame: 300 m/s at the flight pace, a fast dive from altitude.
const DIVE: f64 = 30.0;

/// Frames between two shots of the dive: one every 300 m.
const DIVE_EVERY: u32 = 10;

/// Returns the frames since the robot sat in the ship with the warm-up over, or nothing while it is
/// still boarding or the boot screen still draws the warm-up: a dive measured before that measures
/// the warm-up, not the dive.
pub fn seated(world: &mut World, notes: &mut Notes, frame: u32) -> Option<u32> {
    let warming = world
        .get_resource::<State<WarmUp>>()
        .is_some_and(|state| *state.get() == WarmUp::Hidden);
    if warming {
        notes.ready = None;
        return None;
    }
    card_ready(world, notes, frame, true)
}

/// Dives the ship from [`TOP`] to [`START`] over the player at 300 m/s, once the robot sits in the
/// ship, the warm-up is over and the ground under the top has settled for [`SETTLE`] frames, shooting
/// every [`DIVE_EVERY`] frames, so a freeze, a flicker or ground that jumps on the way down shows on
/// the frames and in the `WATCH` lines, looking toward the highest land near. It boards by itself.
/// `PROBE_BLOOM=off` dives with bloom off.
pub fn dive(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    let Some(t) = seated(world, notes, frame) else {
        return card_wait(frame);
    };
    let at = player_at(world);
    let up = at.normalize();
    let east = landward(world, up);
    if t == 1 {
        world.resource_mut::<abstractions::screens::HideHud>().0 = true;
        pace(world, FLIGHT);
        if std::env::var("PROBE_BLOOM").as_deref() == Ok("off") {
            world.resource_mut::<Persistent<Settings>>().graphics.bloom = false;
        }
    }
    let fall = f64::from(t.saturating_sub(SETTLE)) * DIVE;
    let high = TOP - fall;
    if high < START {
        return Act::Next;
    }
    hover(world, up, high, (east, PITCH));
    if t >= SETTLE && (t - SETTLE).is_multiple_of(DIVE_EVERY) {
        let clearance = world.resource::<ShipTelemetry>().altitude_ground;
        eprintln!(
            "PROBE dive {high:.0} m over the sea, {clearance:.0} m clear, passes {}",
            passes(world)
        );
        shot(world, &format!("dive-{high:05.0}m"));
    }
    Act::Wait
}
