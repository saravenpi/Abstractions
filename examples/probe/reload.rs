//! A reload as the player sees it: the pistol held in one hand and the rifle held in two, each
//! emptied, given rounds and reloaded with the reload key, shot at eight moments of the reload,
//! from close behind the robot and through its eyes.

use abstractions::craft::Pack;
use abstractions::craft::gun::GunKind;
use abstractions::craft::gun::reload::RELOAD_KEY;
use abstractions::craft::matter::Mineral;
use abstractions::craft::pack::SlotEntry;

use super::*;

/// The guns reloaded: one held in one hand, one in two.
const RELOADED: [GunKind; 2] = [GunKind::FlintlockPistol, GunKind::MineralRifle];

/// The frame of a gun's turn at which the reload key is pressed: the gun is drawn and still.
const PRESS: u32 = 40;

/// The views of the reload: close behind the robot, then through its eyes.
const VIEWS: [(ViewMode, &str); 2] = [(ViewMode::Third, "third"), (ViewMode::First, "first")];

/// The shares of the reload at which a shot is taken, from the gun brought in to the hold again.
const MOMENTS: [f32; 8] = [0.05, 0.18, 0.3, 0.42, 0.55, 0.68, 0.8, 0.95];

/// Rounds put in the pack for the reload.
const ROUNDS: u16 = 30;

/// Returns the frames of the reload of `kind` at the share `share`, from the press of the key.
fn frames(kind: GunKind, share: f32) -> u32 {
    (share * kind.stats().reload / WALK as f32).round() as u32
}

/// Empties the gun in hand and puts rounds of its kind in the pack, so the reload key starts a
/// reload.
fn empty(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    let Some((_, id)) = gun_slot(&pack) else {
        return;
    };
    let Some(gun) = pack.gun_mut(id) else {
        return;
    };
    (gun.loaded, gun.ammo) = (0, None);
    let stuff = gun.kind.stats().ammo.stuff(Mineral::Basalt);
    pack.add_stack(stuff, Mineral::Basalt.material(), ROUNDS);
}

/// Takes the rounds of the reloaded guns back out of the pack, so the stages after this one find
/// the hotbar as they would have.
fn unload(world: &mut World) {
    let rounds = RELOADED.map(|kind| kind.stats().ammo.stuff(Mineral::Basalt));
    let mut pack = world.resource_mut::<Pack>();
    for entry in &mut pack.grid {
        if matches!(entry, Some(SlotEntry::Stack { stuff, .. }) if rounds.contains(stuff)) {
            *entry = None;
        }
    }
    pack.sync_views();
}

/// The pistol and the rifle reloaded at the base, close behind the robot and then in first person:
/// shots `g03-<n>-<view>-<kind>-<percent>`. An armed robot faces where the camera looks, so the
/// third person shots see its back, as the player does. Look for the gun brought in to the chest
/// with its muzzle tipped up, the free hand going down to the belt, up to the well under the gun
/// and back, and the gun back at the hold at the end, with no hand through the body or the gun.
pub fn armed_reload(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let turn = PRESS + frames(GunKind::MineralRifle, 1.0) + 20;
    let (index, step) = (frame / turn, frame % turn);
    let (kind, (mode, seen)) = (
        RELOADED[index as usize % 2],
        VIEWS[(index as usize / 2).min(1)],
    );
    if index >= 4 {
        close(world, false);
        view(world, ViewMode::Third, ViewMode::First);
        disarm(world);
        unload(world);
        return Act::Next;
    }
    if step == 1 {
        close(world, true);
        view(world, mode, ViewMode::First);
        let feet = ground(world, base.wake, 0.0);
        stand(world, feet, base.pad, -0.1);
        if !arm(world, kind) {
            return Act::Fail("no free hotbar slot for a gun".into());
        }
    }
    if let Some((slot, _)) = gun_slot(world.resource::<Pack>()) {
        hold_slot(world, slot, step);
    }
    if step == PRESS - 2 {
        empty(world);
    }
    tap(world, RELOAD_KEY, step, PRESS);
    let at = MOMENTS
        .iter()
        .find(|share| PRESS + frames(kind, **share) == step);
    if let Some(share) = at {
        let percent = (share * 100.0).round() as u32;
        shot(world, &format!("g03-{index}-{seen}-{kind:?}-{percent}"));
    }
    Act::Wait
}
