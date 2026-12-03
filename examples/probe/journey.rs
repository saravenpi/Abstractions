//! The journey screen on its key: the goal across the top and the quests on the current step,
//! three steps down, the achievements grouped by branch, far down the list where it has
//! scrolled, then back on the current step: shots `j0` to `j4`.

use abstractions::journey::Journey;
use abstractions::journey::screen::View;

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "journey";

/// Says what the screen chose and shoots it as `name`.
fn shoot(world: &mut World, name: &str) {
    let view = *world.resource::<View>();
    let chose = format!(
        "list {:?}, quest {}, achievement {}",
        view.list, view.quest, view.node
    );
    say(STAGE, &format!("{name}: {chose}"));
    shot(world, name);
}

/// Taps `code` `times` times, three frames apart, from frame `from` on.
fn taps(world: &mut World, code: KeyCode, frame: u32, (from, times): (u32, u32)) {
    for at in (0..times).map(|step| from + 3 * step) {
        tap(world, code, frame, at);
    }
}

/// Opens the screen on its key, walks its lists with the arrows, goes back to the current step
/// on its key, and closes the screen.
pub fn play_journey(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let key = bound(world, |s| s.controls.keys.journey);
    if frame == 1 {
        tidy(world);
    }
    tap(world, key, frame, 10);
    let open = *world.resource::<State<Journey>>().get() == Journey::Open;
    match frame {
        40 if !open => return gave_up(world, STAGE, "the journey key did not open the screen"),
        40 => shoot(world, "j0-quests"),
        41..=50 => taps(world, KeyCode::ArrowDown, frame, (41, 3)),
        70 => shoot(world, "j1-quest-later"),
        71..=72 => tap(world, KeyCode::ArrowRight, frame, 71),
        100 => shoot(world, "j2-achievements"),
        101..=170 => taps(world, KeyCode::ArrowDown, frame, (101, 20)),
        200 => shoot(world, "j3-achievement-far"),
        201..=202 => tap(world, KeyCode::KeyC, frame, 201),
        230 => shoot(world, "j4-current-step"),
        231..=232 => tap(world, key, frame, 231),
        260 => return Act::Next,
        _ => {}
    }
    Act::Wait
}
