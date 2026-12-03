//! Toasts for what other areas already announce: the line of the pack after a pick, the lines of
//! the ground and of the session, a friend who joins or leaves, and the note of the workshop when
//! something was made or put on. Each system here turns one of them into a `Toast`, so the area
//! that owns the event needs no change. What was heard last is kept in [`Heard`].

use bevy::prelude::*;

use super::{recipes, words};
use crate::condition::{Condition, PARTS, Part, tune::BROKEN};
use crate::craft::Pack;
use crate::craft::ground::Note;
use crate::craft::pack::Notice;
use crate::craft::ui::Bench;
use crate::net::{PlayerJoined, PlayerLeft, SessionNotice};
use crate::ship::Ship;
use crate::ui::Toast;

/// What the feed heard last, to tell a new event from one already told.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Heard {
    /// Seconds the notice of the pack had left when it was read last.
    pub notice: f32,
    /// The tool made last and the note of the workshop, once read.
    pub bench: Option<(Option<u32>, String)>,
    /// Which parts of the robot were broken, once read.
    pub broken: Option<[bool; PARTS]>,
    /// The damage of the ship at its last touchdown, once known.
    pub damage: Option<f64>,
}

/// Returns which parts of the robot are broken in `condition`, in the order of `Part::ALL`.
pub fn broken(condition: &Condition) -> [bool; PARTS] {
    Part::ALL.map(|part| condition.of(part) < BROKEN)
}

/// Forgets what was heard in the world before and takes the world entered as it is, so nothing
/// it already holds is told as news.
pub fn reset(
    mut commands: Commands,
    bench: Option<Res<Bench>>,
    condition: Option<Res<Condition>>,
    ships: Query<&Ship>,
) {
    commands.insert_resource(Heard {
        bench: bench.map(|bench| (bench.made, bench.note.clone())),
        broken: condition.map(|condition| broken(&condition)),
        damage: ships.iter().next().map(|ship| ship.damage),
        ..Heard::default()
    });
}

/// Tells what the robot just picked up, or why it picked nothing, once per line of the pack,
/// with how far it got the tracked recipe.
pub fn picked(
    (notice, pack): (Res<Notice>, Option<Res<Pack>>),
    mut heard: ResMut<Heard>,
    mut toasts: MessageWriter<Toast>,
) {
    let fresh = notice.left > heard.notice;
    heard.notice = notice.left;
    if let Some(line) = notice.shown().filter(|_| fresh) {
        let toast = words::pickup(line);
        toasts.write(match pack.as_deref() {
            Some(pack) => recipes::detailed(toast, pack),
            None => toast,
        });
    }
}

/// Tells each line of the ground: why a thing could not be put down or taken, a boss slain.
pub fn ground(mut notes: MessageReader<Note>, mut toasts: MessageWriter<Toast>) {
    for Note(line) in notes.read() {
        toasts.write(words::ground(line));
    }
}

/// Tells each line of the session: a pin placed, removed or reached, and what the network says.
pub fn session(mut notices: MessageReader<SessionNotice>, mut toasts: MessageWriter<Toast>) {
    for notice in notices.read() {
        toasts.write(words::session(&notice.line));
    }
}

/// Tells each friend who joined or left the session.
pub fn friends(
    mut joined: MessageReader<PlayerJoined>,
    mut left: MessageReader<PlayerLeft>,
    mut toasts: MessageWriter<Toast>,
) {
    for player in joined.read() {
        toasts.write(words::presence(&player.name, true));
    }
    for player in left.read() {
        toasts.write(words::presence(&player.name, false));
    }
}

/// Tells what the workshop made or the robot put on, when the note of the screen says so anew.
/// The toast waits for the screen to close.
pub fn crafted(bench: Res<Bench>, mut heard: ResMut<Heard>, mut toasts: MessageWriter<Toast>) {
    let same = |(made, note): &(Option<u32>, String)| *made == bench.made && *note == bench.note;
    if heard.bench.as_ref().is_some_and(same) {
        return;
    }
    let first = heard.bench.is_none();
    heard.bench = Some((bench.made, bench.note.clone()));
    if let Some(toast) = words::bench(&bench.note).filter(|_| !first) {
        toasts.write(toast);
    }
}
