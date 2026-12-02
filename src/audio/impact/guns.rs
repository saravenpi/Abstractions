//! What a gun adds to the close shot of [`crate::audio::hit`]: the far report that rolls on after it,
//! heard from much farther, and the casing a rifle throws; and in the hands, the reload of each
//! family of gun.
//!
//! Two families exist today. The rifle is a bolt action: its casing falls as the bolt is worked,
//! its reload opens the bolt, seats the rounds and closes it. The pistol is a flintlock: no
//! casing, a lower and duller report of black powder, and a ramrod to reload.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::{Rotor, origin};
use super::strike::Strike;
use super::tune::{HAND_REACH, RELOAD_END, REPORT_REACH, SIZES};
use super::{far, send};
use crate::audio::Gunshot;
use crate::audio::spatial::{Listener, Sound};
use crate::craft::Pack;
use crate::craft::gun::{GunKind, GunState};
use crate::effects::{Quake, Shock};

/// Size of the report of a flintlock against a rifle: a slower charge, lower and longer.
const FLINT_SIZE: f32 = 1.4;

/// Returns the far report of a shot of a rifle or not, and the casing the rifle throws.
pub fn shot(rifle: bool) -> (Strike, Option<Strike>) {
    let report = Strike {
        size: if rifle { 1.0 } else { FLINT_SIZE },
        ..Strike::of(Kind::Report, Matter::Robot, if rifle { 1.0 } else { 0.85 })
    };
    let casing = rifle.then(|| Strike::of(Kind::Casing, Matter::Robot, 0.5));
    (report, casing)
}

/// Plays the report of every gunshot from its muzzle, and the casing of a rifle.
pub fn shots(
    mut shots: MessageReader<Gunshot>,
    listener: Res<Listener>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for fired in shots.read() {
        let (report, casing) = shot(fired.rifle);
        send(&mut sounds, rotor.turn(report), far(fired.at, REPORT_REACH));
        if let Some(casing) = casing {
            let from = origin(&listener, fired.at, HAND_REACH);
            send(&mut sounds, rotor.turn(casing), from);
        }
    }
}

/// Returns what a reload of a rifle or not sounds like when it starts, given the seconds it had
/// left last frame and has left now: the bolt opened or the ramrod, as it starts; the round seated,
/// as it ends; nothing when it runs on, and nothing when it is broken off early.
pub fn reload(rifle: bool, (was, now): (f32, f32)) -> Option<Kind> {
    let started = was <= 0.0 && now > 0.0;
    let ended = was > 0.0 && was <= RELOAD_END && now <= 0.0;
    match (started, ended) {
        (true, _) if rifle => Some(Kind::Bolt),
        (true, _) => Some(Kind::Ramrod),
        (_, true) => Some(Kind::Load),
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
    let rifle = pack
        .held_gun()
        .is_some_and(|gun| gun.kind == GunKind::MineralRifle);
    let step = reload(rifle, (*was, state.reloading));
    *was = state.reloading;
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
