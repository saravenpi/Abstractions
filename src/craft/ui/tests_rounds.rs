//! Tests of the action of the held gun beside the hotbar: it reads as an action, it names the
//! next kind of round the pack holds, and a gun with no other kind shows none.

use super::rounds::rounds_line;
use crate::craft::Pack;
use crate::craft::gun::{Ammo, GunKind, Load};
use crate::craft::matter::{Mineral, Stuff};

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
