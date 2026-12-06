//! What a line sent from the chat does. A plain line shows in the chat of this game only, and the
//! first one brings a note that talking to other players comes later. A line that starts with a
//! slash is a command: a development build runs it and shows its answer, and a release build,
//! which has no command compiled in, refuses it.

use bevy::prelude::*;

#[cfg(feature = "dev")]
use super::commands::run;
use super::field::Field;
use super::log::Log;

/// What the chat says after the first plain line: it reaches no other player yet.
pub const NOTE: &str = "Chat with other players comes with 0.19.";

/// What a build without the developer commands answers a command.
pub const REFUSAL: &str = "Commands are for development builds.";

/// The sign a command starts with.
const COMMAND: char = '/';

/// Returns the answer that refuses every command in a build where `dev` is false, and nothing in
/// a development build, where commands run.
pub fn refused(dev: bool) -> Option<&'static str> {
    (!dev).then_some(REFUSAL)
}

/// Runs no command: a build without the developer commands has none, and [`refused`] answers
/// before this is reached.
#[cfg(not(feature = "dev"))]
fn run(_world: &mut World, _body: &str) -> Result<String, String> {
    Err(REFUSAL.to_string())
}

/// Run condition: a line waits for its answer.
pub(super) fn waiting(field: Res<Field>) -> bool {
    !field.sent.is_empty()
}

/// Returns what the chat answers `line`: the note after the first plain line, the answer of a
/// command or why it failed, or nothing.
fn answer(world: &mut World, line: &str) -> Option<String> {
    let Some(body) = line.strip_prefix(COMMAND) else {
        let mut log = world.resource_mut::<Log>();
        let first = !std::mem::replace(&mut log.noted, true);
        return first.then(|| NOTE.to_string());
    };
    let said = match refused(cfg!(feature = "dev")) {
        Some(refusal) => Err(refusal.to_string()),
        None => run(world, body),
    };
    let (Ok(words) | Err(words)) = said;
    Some(words).filter(|words| !words.is_empty())
}

/// Shows every line sent in the chat, each followed by its answer, at the time of play.
pub(super) fn send(world: &mut World) {
    let lines = std::mem::take(&mut world.resource_mut::<Field>().sent);
    for line in lines {
        let answer = answer(world, &line);
        let now = world.resource::<Time>().elapsed_secs_f64();
        let mut log = world.resource_mut::<Log>();
        log.say(line, now);
        if let Some(answer) = answer {
            log.say(answer, now);
        }
    }
}
