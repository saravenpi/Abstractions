//! Carries the scene, the volumes and the cues to the audio thread, and starts the stream.

use std::sync::Arc;

use bevy::audio::Volume;
use bevy::prelude::*;

use super::cue::AudioCue;
use super::scene::{AudioScene, Waking};
use super::shared::{Param, Shared, unit};
use super::source::Synth;
use super::spatial::house::flat;
use super::spatial::{Ground, Listener, Sound, Spot, spot};
use crate::settings::{Persistent, Settings};

/// The game side of the bridge to the audio thread.
#[derive(Resource, Debug, Default)]
pub(super) struct Bridge(pub(super) Arc<Shared>);

/// Marks the entity that plays the synthesiser.
#[derive(Component, Debug)]
struct Speaker;

/// Spawns the one entity that plays the synthesiser for the whole run.
///
/// Without an audio device Bevy never starts the stream: the entity waits and nothing else happens.
fn start(mut commands: Commands, bridge: Res<Bridge>, mut synths: ResMut<Assets<Synth>>) {
    let synth = synths.add(Synth::new(bridge.0.clone()));
    commands.spawn((Speaker, AudioPlayer(synth), playback()));
}

/// Returns how the stream plays: once, and muted in tests, where a machine with speakers would play it.
fn playback() -> PlaybackSettings {
    match cfg!(test) {
        true => PlaybackSettings::ONCE.muted(),
        false => PlaybackSettings::ONCE,
    }
}

/// Sets the stream to unity gain once it plays.
///
/// Bevy starts a stream at the global volume, which is the master setting. The mixer applies the
/// master volume itself, smoothly, so it must not be applied twice.
fn unity(mut sinks: Query<&mut AudioSink, (With<Speaker>, Added<AudioSink>)>) {
    for mut sink in &mut sinks {
        sink.set_volume(Volume::Linear(1.0));
    }
}

/// Publishes the scene, the turn of the head of the listener, how far it is in a cave and the
/// volume settings, the sounds of
/// the world held to how far they have come up after a load.
fn publish(
    (scene, listener): (Res<AudioScene>, Res<Listener>),
    settings: Res<Persistent<Settings>>,
    waking: Res<Waking>,
    bridge: Res<Bridge>,
) {
    bridge.0.publish(&scene, &settings.audio);
    bridge.0.talk.set_volume(settings.audio.voice);
    bridge.0.turn.store(listener.turn);
    bridge.0.set(Param::Cave, unit(listener.cave));
    let world = bridge.0.get(Param::World) * unit(waking.0);
    bridge.0.set(Param::World, world);
}

/// A cue to cross this frame: how much it matters, the cue, and how it reaches the ears.
pub(super) type Pending = (f32, AudioCue, Spot);

/// Returns how much `cue` heard as `spot` matters when the queue to the audio thread is full: the
/// interface first, then the louder.
pub(super) fn rank(cue: AudioCue, spot: &Spot) -> f32 {
    match cue.is_interface() {
        true => f32::INFINITY,
        false => spot.air + spot.body,
    }
}

/// Pushes `pending` to the audio thread through `shared`, the one that matters most first, and
/// returns how many found the queue full and were lost.
pub(super) fn send(pending: &mut [Pending], shared: &Shared) -> usize {
    pending.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    pending
        .iter()
        .filter(|(_, cue, spot)| !shared.push(*cue, spot))
        .count()
}

/// Queues the cues written this frame: the flat ones as they are, ringing in the hall of the habitat
/// when the ears are in it, and each sound of the world
/// with how it reaches the listener from where it starts. A sound under the floor of hearing even
/// with nothing in its way is dropped before the ground between is read. When the queue is full,
/// the interface and the louder sounds go first and the quietest are lost.
fn forward(
    (mut cues, mut sounds): (MessageReader<AudioCue>, MessageReader<Sound>),
    (listener, ground): (Res<Listener>, Ground),
    bridge: Res<Bridge>,
    mut pending: Local<Vec<Pending>>,
) {
    pending.clear();
    pending.extend(cues.read().map(|cue| {
        let heard = flat(&listener, *cue);
        (rank(*cue, &heard), *cue, heard)
    }));
    for sound in sounds.read() {
        let open = ground.open(sound.from);
        if !spot(&listener, sound.from, open).heard() {
            continue;
        }
        let between = ground.hide(&listener, sound.from, open);
        let heard = spot(&listener, sound.from, between);
        pending.push((rank(sound.cue, &heard), sound.cue, heard));
    }
    let lost = send(&mut pending, &bridge.0);
    if lost > 0 {
        debug!("{lost} sounds lost to a full audio queue, the quietest of this frame");
    }
}

/// Registers the feeding systems.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Bridge>()
        .init_resource::<Waking>()
        .add_systems(Startup, start)
        .add_systems(Update, unity)
        .add_systems(PostUpdate, (publish, forward));
}
