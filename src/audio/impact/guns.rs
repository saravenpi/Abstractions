//! The sounds of a gun, by its kind as [`super::arsenal`] gives them: the close shot from its muzzle,
//! the far report that rolls on after it, heard from much farther, and the casing it throws; and in
//! the hands, the reload of the gun held.

use bevy::prelude::*;

use super::arsenal::{blast, casing, cycle, loose, report};
use super::kind::{Kind, Matter};
use super::pick::origin;
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{HAND_REACH, RELOAD_END, REPORT_REACH, SIZES};
use super::{far, send};
use crate::audio::Gunshot;
use crate::audio::cue::AudioCue;
use crate::audio::spatial::tune::HIT;
use crate::audio::spatial::{Listener, Sound};
use crate::craft::Pack;
use crate::craft::gun::{GunKind, GunState};
use crate::effects::{Quake, Shock};

/// Plays every gunshot by the kind of its gun: the close shot from its muzzle, its report, and the
/// casing it throws.
pub fn shots(
    mut shots: MessageReader<Gunshot>,
    listener: Res<Listener>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for fired in shots.read() {
        let close = origin(&listener, fired.at, HIT.0);
        if let Some(sound) = blast(fired.kind) {
            sounds.write(Sound {
                cue: AudioCue::Hit(sound),
                from: close,
            });
        }
        if let Some(strike) = loose(fired.kind) {
            send(&mut sounds, rotor.turn(strike), close);
        }
        if let Some(strike) = report(fired.kind) {
            send(&mut sounds, rotor.turn(strike), far(fired.at, REPORT_REACH));
        }
        if let Some(strike) = casing(fired.kind) {
            let from = origin(&listener, fired.at, HAND_REACH);
            send(&mut sounds, rotor.turn(strike), from);
        }
    }
}

/// Returns what a reload of a gun of `kind` sounds like, given the seconds it had left last frame
/// and has left now: its first sound as it starts, its last as it ends, nothing when it runs on,
/// and nothing when it is broken off early.
pub fn reload(kind: GunKind, (was, now): (f32, f32)) -> Option<Kind> {
    let started = was <= 0.0 && now > 0.0;
    let ended = was > 0.0 && was <= RELOAD_END && now <= 0.0;
    let (first, last) = cycle(kind);
    match (started, ended) {
        (true, _) => Some(first),
        (_, true) => last,
        _ => None,
    }
}

/// Plays the reload of the gun the robot holds, in its hands.
pub fn reloads(
    (state, pack): (Option<Res<GunState>>, Option<Res<Pack>>),
    listener: Res<Listener>,
    (mut was, mut rotor): (Local<f32>, ResMut<Rotor>),
    mut sounds: MessageWriter<Sound>,
) {
    let (Some(state), Some(pack)) = (state, pack) else {
        return;
    };
    let left = (*was, state.reloading);
    *was = state.reloading;
    let step = pack.held_gun().and_then(|gun| reload(gun.kind, left));
    let (Some(kind), Some(body)) = (step, listener.body) else {
        return;
    };
    let at = state.muzzle_world.unwrap_or(body);
    let strike = Strike::of(kind, Matter::Robot, 0.6);
    send(
        &mut sounds,
        rotor.turn(strike),
        origin(&listener, at, HAND_REACH),
    );
}

/// Returns the boom of an explosion `radius` metres wide: a blast in the soil, deeper the wider.
pub fn blast(radius: f32) -> Strike {
    Strike {
        size: radius.clamp(SIZES.0, SIZES.1),
        ..Strike::of(Kind::Blast, Matter::Soil, 1.0)
    }
}

/// Plays the boom of every explosion from where it burst, heard as far as the report of a gun:
/// the shell of this machine and those of the others alike.
pub fn blasts(
    mut quakes: MessageReader<Quake>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for quake in quakes.read().filter(|quake| quake.shock == Shock::Blast) {
        let from = far(quake.at, REPORT_REACH);
        send(&mut sounds, rotor.turn(blast(quake.size)), from);
    }
}
