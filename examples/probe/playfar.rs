//! The middle steps of the map stage, on the charts: the card of a moon, the card of the home
//! planet scrolled down to its last facts, then the stars of the galaxy and the galaxies.

use super::*;

/// Takes the shot `name` and moves the stage to its next step.
fn shoot(world: &mut World, play: &mut Play, frame: u32, name: &str) {
    shot(world, name);
    play.next(frame);
}

/// Presses Page Down once every four frames while `held` is from 10 to 40, eight presses that
/// scroll the facts of the detail panel down.
fn page_down(world: &mut World, held: u32) {
    if (10..42).contains(&held) && held % 4 < 2 {
        key(world, KeyCode::PageDown, held.is_multiple_of(4));
    }
}

/// Steps 5 to 9 of the map stage: shots `e13b` to `e16`.
pub fn far_steps(world: &mut World, play: &mut Play, frame: u32) -> Option<Act> {
    let held = play.held(frame);
    let moon = |target: Target, _: BodyId| matches!(target, Target::Body(body) if body.moon != 0);
    let home = |target: Target, here: BodyId| target == Target::Body(here);
    let level = [KeyCode::Digit3, KeyCode::Digit4][usize::from(play.step == 9)];
    match (play.step, held) {
        (5, 1) => choose_row(world, "play map e13b", moon),
        (5, 60) => shoot(world, play, frame, "e13b-map-moon-card"),
        (6, 1) => choose_row(world, "play map e13c", home),
        (6, 80) => shoot(world, play, frame, "e13c-map-card-scrolled"),
        (7, 80) => shoot(world, play, frame, "e13d-map-card-end"),
        (6 | 7, _) => page_down(world, held),
        (8, 70) => shoot(world, play, frame, "e15-map-stars"),
        (9, 70) => shoot(world, play, frame, "e16-map-galaxies"),
        (8 | 9, _) => press(world, level, held),
        _ => {}
    }
    None
}
