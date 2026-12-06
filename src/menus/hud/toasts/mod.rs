//! The toasts: short messages that say something happened, such as an item picked up, a full
//! pack, a discovery. Any area writes a `ui::Toast`; this is the one place that shows them.
//!
//! They stand in a column at the right edge of the screen, its foot above the line of the hotbar
//! and its prompt. It is the one corner of the HUD that is free in every context: the place and
//! the weather are top left, the compass and the banner top centre, the minimap top right, the
//! instruments and the frame of the robot bottom left, the hotbar and the prompt bottom centre,
//! the crosshair in the middle. The column never reaches up to the minimap.
//!
//! A toast enters, holds for as long as its weight asks and leaves (`time`). Repeats count up in
//! one toast (`gain`), at most `tune::VISIBLE` show and the rest queue (`stack`). Behind a menu
//! nothing enters: the HUD is hidden, the toasts wait, and the stale ones are dropped. The
//! setting keeps all of them, the important ones or none. While the player hides the interface
//! only the toast that says so shows, over the hidden view (`hidden`).

#[cfg(feature = "dev")]
pub(super) mod dev;
mod feed;
mod feed_world;
mod gain;
mod hidden;
mod look;
mod recipes;
mod stack;
#[cfg(test)]
mod tests_dull;
#[cfg(test)]
mod tests_feed;
#[cfg(test)]
mod tests_hidden;
#[cfg(test)]
mod tests_landing;
#[cfg(test)]
mod tests_place;
#[cfg(test)]
mod tests_recipes;
#[cfg(test)]
mod tests_rules;
#[cfg(test)]
mod tests_stack;
#[cfg(test)]
mod tests_view;
mod time;
mod tune;
mod view;
mod words;

pub(super) use view::layer;

use bevy::prelude::*;

use self::stack::Stack;
use crate::audio::{AudioCue, ChirpKind};
use crate::computer::RouteStatus;
use crate::condition::{Condition, Respawn};
use crate::craft::Pack;
use crate::craft::build::Learnt;
use crate::craft::ground::Note;
use crate::craft::pack::Notice;
use crate::craft::ui::Bench;
use crate::net::{PlayerJoined, PlayerLeft, SessionNotice};
use crate::screens::{HideHud, Screen, in_control, toggle_interface};
use crate::settings::{Persistent, Settings, Toasts};
use crate::ship::ShipEvent;
use crate::ui::{Toast, Weight};

/// Returns whether the `setting` lets a toast of `weight` show: all of them, only what the
/// player should act on and what is rare, or none.
pub fn passes(setting: Toasts, weight: Weight) -> bool {
    match setting {
        Toasts::All => true,
        Toasts::Important => matches!(weight, Weight::Warn | Weight::Great),
        Toasts::Off => false,
    }
}

/// Returns the sound of a toast of `weight` as it enters: nothing for an ordinary one, a soft
/// tick for something the player worked for, the refusal for a warning, and the bright trill of
/// a discovery for something rare.
pub fn cue(weight: Weight) -> Option<AudioCue> {
    match weight {
        Weight::Note => None,
        Weight::Good => Some(AudioCue::UiMove),
        Weight::Warn => Some(AudioCue::UiCancel),
        Weight::Great => Some(AudioCue::Chirp(ChirpKind::Delight)),
    }
}

/// Takes the toasts written since the last frame that the setting lets through, and none while
/// the interface is hidden.
fn take(
    mut toasts: MessageReader<Toast>,
    settings: Res<Persistent<Settings>>,
    hidden: Option<Res<HideHud>>,
    mut stack: ResMut<Stack>,
) {
    let shown = !hidden.is_some_and(|hidden| hidden.0);
    for toast in toasts.read() {
        if shown && passes(settings.gameplay.toasts, toast.weight) {
            stack.push(toast.clone());
        }
    }
}

/// Moves the stack one frame on, and sounds the heaviest toast that entered. `open` is whether
/// the player controls the game: behind a menu nothing enters.
fn tick(
    In(open): In<bool>,
    time: Res<Time>,
    mut stack: ResMut<Stack>,
    mut cues: MessageWriter<AudioCue>,
) {
    let entered = stack.tick(time.delta_secs(), open);
    if let Some(sound) = entered.and_then(cue) {
        cues.write(sound);
    }
}

/// Run condition: a toast shows or waits.
fn busy(stack: Res<Stack>) -> bool {
    !stack.idle()
}

/// Empties the stack for the world being entered, or for the robot that rises again: what it was
/// told before it fell is no longer true.
fn clear(mut stack: ResMut<Stack>) {
    *stack = Stack::default();
}

/// Registers the systems that turn what other areas announce into toasts.
fn feeds(app: &mut App) {
    let heard = (
        feed::picked.run_if(resource_exists_and_changed::<Notice>),
        feed::ground.run_if(on_message::<Note>),
        feed::session.run_if(on_message::<SessionNotice>),
        feed::friends.run_if(on_message::<PlayerJoined>.or_else(on_message::<PlayerLeft>)),
        feed::crafted.run_if(resource_exists_and_changed::<Bench>),
        recipes::learnt.run_if(on_message::<Learnt>),
        recipes::ready.run_if(resource_exists_and_changed::<Pack>),
        feed_world::arrived.run_if(resource_exists_and_changed::<RouteStatus>),
        feed_world::hurt.run_if(resource_exists_and_changed::<Condition>),
        feed_world::dulled.run_if(resource_exists_and_changed::<Pack>),
        feed_world::landed.run_if(on_message::<ShipEvent>),
    );
    app.add_observer(feed_world::engaged).add_systems(
        Update,
        heard.before(take).run_if(in_state(Screen::Gameplay)),
    );
}

/// Registers the toasts: the messages they read, the feeds, the stack and its view.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Toast>()
        .add_message::<AudioCue>()
        .add_message::<Note>()
        .add_message::<SessionNotice>()
        .add_message::<PlayerJoined>()
        .add_message::<PlayerLeft>()
        .add_message::<ShipEvent>()
        .add_message::<Learnt>()
        .add_message::<Respawn>()
        .init_resource::<Stack>()
        .init_resource::<feed::Heard>()
        .add_systems(OnEnter(Screen::Gameplay), (clear, feed::reset))
        .add_systems(Update, clear.run_if(on_message::<Respawn>).before(take))
        .add_systems(
            Update,
            (
                hidden::told
                    .run_if(resource_exists_and_changed::<HideHud>)
                    .after(toggle_interface),
                take.run_if(on_message::<Toast>),
                in_control.pipe(tick).run_if(busy),
                view::draw.run_if(resource_changed::<Stack>),
            )
                .chain()
                .run_if(in_state(Screen::Gameplay)),
        );
    feeds(app);
}
