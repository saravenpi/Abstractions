//! Reloading: the kind of round picked for a gun, the rounds the pack holds of it, putting back the
//! rounds of another kind and filling the gun, and spending a round when it fires.

use super::load::{LOADS, Load, fits};
use super::tune::BURST_GAP;
use super::{Ammo, Gun, GunKind, GunState};
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};

/// Key that reloads the held gun, as the details of a gun and of a bullet show it.
pub const RELOAD_KEY: bevy::input::keyboard::KeyCode = bevy::input::keyboard::KeyCode::KeyR;

/// Key that picks the next kind of round for the held gun and reloads it.
pub const LOAD_KEY: bevy::input::keyboard::KeyCode = bevy::input::keyboard::KeyCode::KeyY;

/// Returns the stuff in the pack a round of `load` for a gun of `ammo` is: the plain round of
/// `mineral`, or the special round of the load.
pub fn round_stuff(ammo: Ammo, load: Load, mineral: Mineral) -> Stuff {
    match load {
        Load::Plain => ammo.stuff(mineral),
        load => Stuff::Round(ammo, load),
    }
}

/// Finds the first plain round of `ammo` in `pack`, preferring the mineral `preferred`.
pub fn find_ammo(pack: &Pack, ammo: Ammo, preferred: Option<Mineral>) -> Option<Mineral> {
    let held = |m: &Mineral| pack.count_of(&ammo.stuff(*m)) > 0 && ammo.minerals().contains(m);
    if let Some(m) = preferred.filter(held) {
        return Some(m);
    }
    ammo.minerals().iter().copied().find(held)
}

/// Returns the mineral a round of `load` for `ammo` would load from `pack`, preferring `preferred`
/// for a plain round, or nothing when the pack holds none.
pub fn find_round(
    pack: &Pack,
    ammo: Ammo,
    (load, preferred): (Load, Option<Mineral>),
) -> Option<Mineral> {
    match load.core() {
        None => find_ammo(pack, ammo, preferred),
        Some(core) => (pack.count_of(&Stuff::Round(ammo, load)) > 0).then_some(core),
    }
}

/// Puts the rounds loaded in gun `gun_id` back in the pack when they are not of the kind picked,
/// and returns false when the pack has no room for them, so the gun keeps them.
fn unload(pack: &mut Pack, gun_id: u32) -> bool {
    let Some(gun) = pack
        .gun(gun_id)
        .filter(|g| g.loaded > 0 && g.load != g.pick)
    else {
        return true;
    };
    let stuff = round_stuff(
        gun.kind.stats().ammo,
        gun.load,
        gun.ammo.unwrap_or(Mineral::Basalt),
    );
    let count = u16::from(gun.loaded);
    if pack.room_for(&stuff) < u32::from(count) {
        return false;
    }
    let material = stuff
        .material(None)
        .unwrap_or_else(|| Mineral::Basalt.material());
    pack.add_stack(stuff, material, count);
    if let Some(gun) = pack.gun_mut(gun_id) {
        (gun.loaded, gun.ammo, gun.load) = (0, None, gun.pick);
    }
    true
}

/// Consumes rounds of the picked kind from `pack` to top up firearm `gun_id`, after putting back
/// rounds of another kind, returning true when any round loaded.
pub fn finish_reload(pack: &mut Pack, gun_id: u32) -> bool {
    if !unload(pack, gun_id) {
        return false;
    }
    let Some((stats, loaded, ammo, pick)) = pack
        .gun(gun_id)
        .map(|g| (g.kind.stats(), g.loaded, g.ammo, g.pick))
    else {
        return false;
    };
    let found = (loaded < stats.capacity).then(|| find_round(pack, stats.ammo, (pick, ammo)));
    let Some(m) = found.flatten() else {
        return false;
    };
    let stuff = round_stuff(stats.ammo, pick, m);
    let avail = pack.count_of(&stuff).min(u32::from(u8::MAX)) as u8;
    let need = (stats.capacity - loaded).min(avail);
    if need == 0 || !pack.take_count(&stuff, u16::from(need)) {
        return false;
    }
    if let Some(gun) = pack.gun_mut(gun_id) {
        (gun.loaded, gun.ammo, gun.load) = (gun.loaded + need, Some(m), pick);
    }
    true
}

/// Picks for gun `gun_id` the next kind of round after the one picked that it fires and that the
/// pack holds, the plain round always, and returns true when the pick changed.
pub fn cycle(pack: &mut Pack, gun_id: u32) -> bool {
    let Some((kind, pick)) = pack.gun(gun_id).map(|g| (g.kind, g.pick)) else {
        return false;
    };
    let ammo = kind.stats().ammo;
    let held = |load: &Load| {
        fits(kind, *load) && (*load == Load::Plain || pack.count_of(&Stuff::Round(ammo, *load)) > 0)
    };
    let next = (1..LOADS.len())
        .map(|step| LOADS[(pick as usize + step) % LOADS.len()])
        .find(held);
    match (next, pack.gun_mut(gun_id)) {
        (Some(load), Some(gun)) => {
            gun.pick = load;
            true
        }
        _ => false,
    }
}

/// Attempts to chamber and fire one round from `gun`, updating ammo, wear, cooldown, and recoil.
pub fn consume_round(gun: &mut Gun, state: &mut GunState) -> Option<(GunKind, Mineral, Mineral)> {
    if gun.loaded == 0 || state.cooldown > 0.0 || state.reloading > 0.0 {
        return None;
    }
    let ammo = gun.ammo.unwrap_or(Mineral::Basalt);
    gun.loaded -= 1;
    if gun.loaded == 0 {
        gun.ammo = None;
    }
    gun.wear = (gun.wear + 0.015).min(1.0);
    let stats = gun.kind.stats();
    state.burst = state.burst.saturating_sub(1);
    state.cooldown = if state.burst > 0 {
        BURST_GAP
    } else {
        stats.cadence
    };
    state.recoil_vel += 2.6 * stats.kick;
    state.recoil = (state.recoil + 0.35 * stats.kick).min(1.2);
    state.flash_age = 0.0;
    Some((gun.kind, gun.barrel, ammo))
}

/// Starts or advances the reload timer for `gun_id`: the reload key tops the gun up or loads the
/// kind picked, the load key picks the next kind and reloads.
pub fn tick_reload(
    pack: &mut Pack,
    state: &mut GunState,
    gun_id: u32,
    (reload, next): (bool, bool),
    dt: f32,
) {
    if state.reloading > 0.0 {
        state.reloading = (state.reloading - dt).max(0.0);
        if state.reloading <= 0.0 {
            finish_reload(pack, gun_id);
        }
        return;
    }
    let cycled = next && cycle(pack, gun_id);
    let Some(gun) = pack.gun(gun_id).filter(|_| reload || cycled) else {
        return;
    };
    let stats = gun.kind.stats();
    let wants = gun.loaded < stats.capacity || (gun.loaded > 0 && gun.load != gun.pick);
    if wants && find_round(pack, stats.ammo, (gun.pick, gun.ammo)).is_some() {
        state.reloading = stats.reload;
    }
}
