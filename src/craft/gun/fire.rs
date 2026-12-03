//! Firearm input handling: aiming down sights, reloading and picking the kind of round, and firing
//! shots.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::ads::ads_step;
use super::flash::{FlashLook, camera_kick, flash, smoke};
use super::reload::{LOAD_KEY, RELOAD_KEY, consume_round, tick_reload};
use super::sight::{Sight, toward};
use super::trigger::{Finger, cone, pull, spread_dir};
use super::{Ammo, GunKind, GunState, Load, ShotFired};
use crate::combat::tune::DRAW_COST;
use crate::condition::{Stamina, luck};
use crate::craft::Pack;
use crate::craft::matter::Mineral;
use crate::effects::Puff;
use crate::player::{SECONDARY, Secondary, hand};
use crate::render::{CameraShake, GameCamera};
use crate::screens::Screen;
use crate::view::CameraPose;

/// Inputs and camera read by [`fire`].
#[derive(SystemParam)]
pub struct FireIo<'w, 's> {
    /// Commands used to spawn muzzle flash point lights.
    commands: Commands<'w, 's>,
    /// Frame delta and elapsed time for timers and deterministic spread.
    time: Res<'w, Time>,
    /// Mouse buttons for firing and ADS.
    buttons: Res<'w, ButtonInput<MouseButton>>,
    /// Keyboard state for reload input.
    keys: Res<'w, ButtonInput<KeyCode>>,
    /// What the right mouse button does since its press: it aims only when it used nothing.
    secondary: Option<Res<'w, Secondary>>,
    /// Latest world-space camera pose from the camera rig.
    pose: Option<Res<'w, CameraPose>>,
    /// Fallback camera global transform when [`CameraPose`] is unavailable.
    cameras: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    /// What the ray of the view meets, for the point the crosshair aims at.
    sight: Sight<'w, 's>,
    /// The look of the flame of a muzzle flash, once built.
    look: Option<Res<'w, FlashLook>>,
}

impl FireIo<'_, '_> {
    /// Returns true while the right mouse button aims down the sights: held, and its press used
    /// nothing the robot aims at.
    fn aims(&self) -> bool {
        self.buttons.pressed(SECONDARY) && hand(self.secondary.as_deref())
    }
}

/// Message writers used when a firearm discharges.
#[derive(SystemParam)]
pub struct FireOut<'w> {
    /// Shot tracer spawn event writer.
    shots: MessageWriter<'w, ShotFired>,
    /// Spatial gunshot audio event writer.
    gunshots: MessageWriter<'w, crate::audio::Gunshot>,
    /// Muzzle smoke puff writer.
    puffs: MessageWriter<'w, Puff>,
    /// What the draw of a bow spends.
    stamina: Option<ResMut<'w, Stamina>>,
    /// The kick a shot gives the camera.
    kicks: MessageWriter<'w, CameraShake>,
}

/// Spends the stamina of a draw of `power` of a full one when a gun of `kind` shoots arrows.
fn tire(out: &mut FireOut, kind: GunKind, power: f32) {
    let drawn = kind.stats().ammo == Ammo::Arrow;
    if let Some(stamina) = out.stamina.as_deref_mut().filter(|_| drawn) {
        stamina.spend(DRAW_COST * power);
    }
}

/// Shows the muzzle of a shot of a gun of `kind` at `origin` along `way`, picked by `seed`: the
/// flash, longer for a harder gun, its smoke, and the kick of the camera. A bow flashes nothing
/// and smokes nothing.
fn muzzle_fx(
    io: &mut FireIo,
    out: &mut FireOut,
    kind: GunKind,
    (origin, way): (Vec3, Vec3),
    seed: u32,
) {
    let stats = kind.stats();
    out.kicks.write(camera_kick(stats.kick));
    if stats.ammo == Ammo::Arrow {
        return;
    }
    let size = (0.7 + 0.3 * stats.kick) * (0.8 + 0.4 * luck(seed ^ 0x6d));
    flash(&mut io.commands, io.look.as_deref(), (origin, way), size);
    smoke(&mut out.puffs, origin, way, seed);
}

/// Returns where the view is and where it looks: the posed view of this frame, else the camera.
fn aim(io: &FireIo) -> (Vec3, Vec3) {
    let pose = io
        .pose
        .as_deref()
        .filter(|p| p.fov > 0.0 && p.rotation.is_finite());
    let cam = pose
        .map(|p| (p.position, p.rotation * Vec3::NEG_Z))
        .or_else(|| {
            io.cameras
                .single()
                .ok()
                .map(|g| (g.translation(), g.forward().as_vec3()))
        });
    cam.unwrap_or((Vec3::ZERO, Vec3::NEG_Z))
}

/// Runs the reload of gun `gun_id` on the keys of `io`: the reload key tops it up, the load key
/// picks the next kind of round and loads it. The pack is marked changed only when the gun
/// changed, so a gun held in the hands does not redraw every view of the pack each frame.
fn reload(io: &FireIo, (pack, state): (&mut ResMut<Pack>, &mut GunState), gun_id: u32, dt: f32) {
    let keys = [RELOAD_KEY, LOAD_KEY].map(|key| io.keys.just_pressed(key));
    let before = pack.gun(gun_id).cloned();
    tick_reload(
        pack.bypass_change_detection(),
        state,
        gun_id,
        keys.into(),
        dt,
    );
    if pack.gun(gun_id) != before.as_ref() {
        pack.set_changed();
    }
}

/// Emits audio, a [`ShotFired`] per pellet, muzzle flash, and smoke for a round of `load`
/// discharged with `power` of a full draw, and spends the stamina of the draw of a bow. The rounds
/// leave the muzzle toward the point the crosshair aims at.
fn emit_shot(
    io: &mut FireIo,
    out: &mut FireOut,
    state: &GunState,
    (kind, barrel, ammo): (GunKind, Mineral, Mineral),
    (wear, power, load): (f32, f32, Load),
) {
    tire(out, kind, power);
    let view = aim(io);
    let origin = state.muzzle_world.unwrap_or_else(|| view.0 + view.1 * 0.65);
    let way = toward(origin, io.sight.point(view), view);
    let seed = (io.time.elapsed_secs() * 1000.0) as u32;
    let stats = kind.stats();
    let wide = cone(&stats, state.ads, wear);
    out.gunshots
        .write(crate::audio::Gunshot { at: origin, kind });
    for pellet in 0..u32::from(stats.pellets) {
        out.shots.write(ShotFired {
            origin,
            dir: spread_dir(way, wide, seed ^ pellet.wrapping_mul(0x9e37_79b9)),
            kind,
            barrel,
            ammo,
            load,
            local: true,
            power,
        });
    }
    muzzle_fx(io, out, kind, (origin, way), seed);
}

/// Handles local firearm ADS, reload, the pick of the kind of round, and firing while the player has
/// control.
pub fn fire(
    mut io: FireIo,
    mut out: FireOut,
    mut pack: ResMut<Pack>,
    mut state: ResMut<GunState>,
    mut last_id: Local<Option<u32>>,
) {
    let held = pack
        .held_gun()
        .map(|g| (g.id, g.wear, g.kind, g.loaded, g.load));
    if held.map(|h| h.0) != *last_id {
        (state.reloading, state.charge, state.burst) = (0.0, 0.0, 0);
        *last_id = held.map(|h| h.0);
    }
    let Some((gun_id, wear, kind, loaded, load)) = held else {
        state.ads = 0.0;
        return;
    };
    let dt = io.time.delta_secs();
    state.ads = ads_step(state.ads, io.aims(), dt);
    reload(&io, (&mut pack, &mut state), gun_id, dt);
    let finger = Finger {
        down: io.buttons.pressed(MouseButton::Left),
        pulled: io.buttons.just_pressed(MouseButton::Left),
        ready: loaded > 0 && state.reloading <= 0.0,
    };
    let Some(power) = pull(&mut state, &kind.stats(), finger, dt) else {
        return;
    };
    let shot = pack
        .gun_mut(gun_id)
        .and_then(|gun| consume_round(gun, &mut state));
    match shot {
        Some(shot) => emit_shot(&mut io, &mut out, &state, shot, (wear, power, load)),
        None if state.cooldown <= 0.0 => state.burst = 0,
        None => {}
    }
}
