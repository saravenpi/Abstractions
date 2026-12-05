//! The robot with something in its hands. The opening of the wingsuit off a cliff with a tool in
//! the hands: the hand slings the tool over the back first, and the arms spread once it let go.
//! Shot as the other openings, with the tool in hand or not on each `PROBE glide` line. And every
//! gun held in third person at the base, at the hip and at the aim, and fired from the aim.

use abstractions::craft::Pack;
use abstractions::craft::gun::{GunKind, KINDS};
use abstractions::craft::matter::Mineral;
use abstractions::craft::pack::{BAR_SLOTS, SlotEntry};

use super::*;

/// Frames each gun is held for: drawn, shot at the hip, raised to the aim, fired, and shot again
/// at the aim once still.
const GUN_FRAMES: u32 = 110;

/// A run off a cliff with the first swung tool of the hotbar drawn: the slot held over the first
/// two frames, then the robot 160 m over the ground at 8.5 m/s and the jump key pressed at once.
pub fn open_cliff_armed(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(slot) = slot_for(world, false).or_else(|| slot_for(world, true)) else {
        return Act::Fail("no tool in the hotbar: run it after the play stages".into());
    };
    let (centre, side) = match open_site(world) {
        Ok(found) => found,
        Err(failed) => return failed,
    };
    hold_slot(world, slot, frame);
    if frame == 3 {
        view(world, ViewMode::Third, ViewMode::First);
        let (from, to) = (centre - side * 160.0, centre);
        stand(
            world,
            ground(world, from, 160.0),
            ground(world, to, 160.0),
            -0.2,
        );
        stand_beside(world, side);
    }
    if frame == 5 {
        let mut bodies = world.query_filtered::<&mut Motion, With<Player>>();
        for mut motion in bodies.iter_mut(world) {
            motion.velocity = Quat::from_rotation_y(motion.yaw) * Vec3::new(0.0, 0.0, -8.5);
        }
    }
    opening(world, frame, ("cliff-armed", 6))
}

/// Returns the first hotbar slot that holds a gun, and the id of that gun.
pub fn gun_slot(pack: &Pack) -> Option<(usize, u32)> {
    let gun = |(slot, entry): (usize, &Option<SlotEntry>)| match entry {
        Some(SlotEntry::Gun(id)) => Some((slot, *id)),
        _ => None,
    };
    pack.grid.iter().take(BAR_SLOTS).enumerate().find_map(gun)
}

/// Puts a loaded gun of `kind` in the hotbar: the first gun there turned into that kind, or else a
/// new one kept in the first free slot. Returns false when no slot of the hotbar takes it.
pub fn arm(world: &mut World, kind: GunKind) -> bool {
    let mut pack = world.resource_mut::<Pack>();
    if gun_slot(&pack).is_none() {
        pack.keep_gun(kind, Mineral::Ironstone);
    }
    let Some((_, id)) = gun_slot(&pack) else {
        return false;
    };
    let Some(gun) = pack.gun_mut(id) else {
        return false;
    };
    gun.kind = kind;
    gun.loaded = kind.stats().capacity;
    gun.ammo = Some(Mineral::Basalt);
    true
}

/// Takes the gun out of the hotbar and the pack again, so the stages after this one find the hands
/// as they were.
pub fn disarm(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    if let Some((slot, id)) = gun_slot(&pack) {
        pack.grid[slot] = None;
        pack.guns.retain(|gun| gun.id != id);
        pack.sync_views();
    }
}

/// Every gun kind in the hands in third person at the base, each at the hip then at the aim:
/// shots `g01-<n>-<kind>-hip` and `g01-<n>-<kind>-aim`. Look for the barrel pointing where the
/// robot looks, the right hand on the grip behind the trigger, the stock behind it at the
/// shoulder for long guns, the left hand under the fore end, and the bow in the left hand. From
/// the aim each gun fires: `-flash` the frame after the trigger, with the flame and the light at
/// the muzzle, `-recoil` mid-kick with the gun pushed back and climbing, `-loose` the frame after
/// a drawn bow or a charged beam lets go, and `-impact` with the dust or sparks where the round
/// struck and, for the rifle and the carbine, a brass casing in the air or on the ground.
pub fn armed_guns(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    guns(world, frame, (ViewMode::Third, "g01"))
}

/// Every gun kind before the eye in first person, at the hip then at the aim and fired: the shots
/// of [`armed_guns`] named `g02`. Look for the whole gun in view at the hip, and at the aim the
/// sights under the middle of the screen with nothing of the gun over it.
pub fn armed_guns_first(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    guns(world, frame, (ViewMode::First, "g02"))
}

/// Holds, aims and fires every gun kind at the base seen through `mode`, its shots named `tag`.
fn guns(world: &mut World, frame: u32, (mode, tag): (ViewMode, &str)) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let (index, step) = (frame / GUN_FRAMES, frame % GUN_FRAMES);
    let Some(&kind) = KINDS.get(index as usize) else {
        disarm(world);
        return Act::Next;
    };
    if step == 1 {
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
    let name = format!("{tag}-{index}-{kind:?}");
    match step {
        40 => shot(world, &format!("{name}-hip")),
        45 => mouse(world, MouseButton::Right, true),
        50 => mouse(world, MouseButton::Left, true),
        51 => shot(world, &format!("{name}-flash")),
        55 => shot(world, &format!("{name}-recoil")),
        70 => mouse(world, MouseButton::Left, false),
        71 => shot(world, &format!("{name}-loose")),
        80 => shot(world, &format!("{name}-impact")),
        105 => shot(world, &format!("{name}-aim")),
        109 => mouse(world, MouseButton::Right, false),
        _ => {}
    }
    Act::Wait
}
