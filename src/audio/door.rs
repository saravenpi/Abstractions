//! The door of the habitat, heard: each time its leaf starts to slide, or turns back, it plays the
//! opening or the closing, timed to the seconds its motor has left, from the door. The sound goes the
//! spatial path of every sound of the world, so a vacuum carries none of it to ears that do not
//! touch the door, and the walls of the habitat dull it as they dull any other sound.

use bevy::prelude::*;

use super::cue::AudioCue;
use super::spatial::tune::DOOR;
use super::spatial::{Listener, Origin, Sound};
use crate::home::{Door, Walls};

/// Seconds the motor of the door is run ahead to read which way it goes and how fast.
const PROBE: f32 = 1.0e-3;

/// Returns which way the door moves, true when it opens, and the seconds its motor runs before it
/// stops, read from the motor itself; nothing while it stands still, shut, open or held.
pub fn motion(door: &Door) -> Option<(bool, f32)> {
    let rate = (door.run(PROBE) - door.phase) / PROBE;
    let open = rate > 0.0;
    let left = if open { 1.0 - door.phase } else { door.phase };
    (rate != 0.0).then(|| (open, left / rate.abs()))
}

/// Returns where ears at `ear` hear the door of `walls` from: the middle of its doorway for ears in
/// the habitat, and the face of its shut leaf, just out of the front wall, for ears outside. The
/// seal and the latch sound in the doorway, open to both sides of the wall.
pub fn source(walls: &Walls, ear: Vec3) -> Vec3 {
    let (door, out) = walls.door();
    match walls.inside(ear) {
        true => door,
        false => door + out * DOOR.1,
    }
}

/// Plays the door each time it starts to move or turns back, as long as the habitat stands on the
/// planet of the ears. A door that stops, held by a body in its doorway, plays again as it goes on.
pub(super) fn slides(
    door: Res<Door>,
    listener: Res<Listener>,
    mut was: Local<Option<bool>>,
    mut sounds: MessageWriter<Sound>,
) {
    let now = motion(&door);
    let before = std::mem::replace(&mut *was, now.map(|(open, _)| open));
    let (Some((open, run)), Some(walls)) = (now, listener.walls.as_ref()) else {
        return;
    };
    if before == Some(open) {
        return;
    }
    sounds.write(Sound {
        cue: AudioCue::Door { open, run },
        from: Origin::At(source(walls, listener.at), DOOR.0),
    });
}

/// Registers the sound of the door, run only when the door changes.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, slides.run_if(resource_exists_and_changed::<Door>));
}
