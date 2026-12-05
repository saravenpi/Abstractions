//! A reload seen from beside the robot: the pistol held in one hand and the rifle held in two,
//! each emptied, given rounds and reloaded with the reload key, shot at five moments of the
//! reload.

use abstractions::craft::Pack;
use abstractions::craft::gun::GunKind;
use abstractions::craft::gun::reload::RELOAD_KEY;
use abstractions::craft::matter::Mineral;

use super::*;

/// The guns reloaded: one held in one hand, one in two.
const RELOADED: [GunKind; 2] = [GunKind::FlintlockPistol, GunKind::MineralRifle];

/// The frame of a gun's turn at which the reload key is pressed: the gun is drawn and still.
const PRESS: u32 = 40;

/// The shares of the reload at which a shot is taken: the gun brought in, the free hand at the
/// belt, on its way to the well, at the well, and back to the hold.
const MOMENTS: [f32; 5] = [0.15, 0.35, 0.55, 0.72, 0.92];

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

/// Turns the camera round the robot to see it from the front and the left, where the hands work.
fn turn_round(world: &mut World) {
    let heading = *world.resource::<Heading>();
    world.write_message(Cut {
        heading: Some(Heading {
            yaw: heading.yaw + 2.2,
            pitch: -0.15,
        }),
    });
}

/// The pistol and the rifle reloaded at the base in third person, seen from the front and the left: shots
/// `g03-<n>-<kind>-<percent>`. Look for the gun brought in to the chest with its muzzle tipped up,
/// the free hand going down to the belt, up to the well under the gun and back, and the gun
/// back at the hip at the end, with no hand through the body or the gun.
pub fn armed_reload(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let turn = PRESS + frames(GunKind::MineralRifle, 1.0) + 20;
    let (index, step) = (frame / turn, frame % turn);
    let Some(&kind) = RELOADED.get(index as usize) else {
        disarm(world);
        return Act::Next;
    };
    if step == 1 {
        view(world, ViewMode::Third, ViewMode::First);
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
        turn_round(world);
    }
    tap(world, RELOAD_KEY, step, PRESS);
    let at = MOMENTS
        .iter()
        .find(|share| PRESS + frames(kind, **share) == step);
    if let Some(share) = at {
        let percent = (share * 100.0).round() as u32;
        shot(world, &format!("g03-{index}-{kind:?}-{percent}"));
    }
    Act::Wait
}
