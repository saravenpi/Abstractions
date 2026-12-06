//! Tests of the action of the held gun beside the hotbar: it reads as an action, it names the
//! next kind of round the pack holds, and a gun with no other kind shows none. A held flashlight
//! shows the charge of its cell, and says why it is dark without one.

use super::rounds::{rounds_line, spare_line};
use crate::craft::Pack;
use crate::craft::gun::{Ammo, GunKind, Load};
use crate::craft::matter::{Device, Mineral, Stuff};
use crate::craft::pack::SlotEntry;

/// Returns a pack whose held slot holds a rifle.
fn rifle() -> Pack {
    let mut pack = Pack::default();
    pack.keep_gun(GunKind::MineralRifle, Mineral::Ironstone)
        .expect("a gun slot");
    pack.bar.held = 0;
    pack
}

/// With only plain rounds there is nothing to switch to; with poison rounds in the pack the line
/// is the action that loads them.
#[test]
fn the_rounds_line_reads_as_an_action() {
    let mut pack = rifle();
    assert_eq!(rounds_line(&pack), None);
    let stuff = Stuff::Round(Ammo::Bullet, Load::Poison);
    let material = stuff.material(None).expect("a core stone");
    pack.add_stack(stuff, material, 4);
    let line = rounds_line(&pack).expect("an action");
    assert!(line.starts_with("Load "), "{line}");
    assert!(line.contains("poison"), "{line}");
}

/// A held flashlight with no cell says how to get one, a loaded one shows its charge and the
/// spare cells, and the line is gone once the flashlight leaves the hand.
#[test]
fn the_flashlight_shows_its_cell() {
    let mut pack = Pack::default();
    pack.grid[0] = Some(SlotEntry::Stack {
        stuff: Stuff::Device(Device::Flashlight),
        material: Device::Flashlight.material(),
        count: 1,
    });
    let dark = spare_line(&pack).expect("a line");
    assert!(dark.contains("workbench"), "{dark}");
    pack.add_stack(Stuff::Device(Device::Cell), Device::Cell.material(), 3);
    pack.cell = 64;
    assert_eq!(spare_line(&pack).as_deref(), Some("Cell 64%: 3 spare"));
    pack.bar.held = 2;
    assert_eq!(spare_line(&pack), None);
}
