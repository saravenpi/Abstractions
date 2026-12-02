//! Tests of the pick of a kind of round: cycling it, and a reload that loads the kind picked and
//! puts the rounds of another kind back in the pack.

use super::reload::{cycle, finish_reload, tick_reload};
use super::{Ammo, GunKind, GunState, Load};
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};

/// Returns a pack with a rifle holding two flint bullets, and its id.
fn rifle() -> (Pack, u32) {
    let mut pack = Pack::default();
    let id = pack
        .keep_gun(GunKind::MineralRifle, Mineral::Ironstone)
        .expect("gun slot");
    let gun = pack.gun_mut(id).expect("gun");
    (gun.loaded, gun.ammo) = (2, Some(Mineral::Flint));
    (pack, id)
}

/// Adds `count` special rounds of `load` for bullets to `pack`.
fn give(pack: &mut Pack, load: Load, count: u16) {
    let stuff = Stuff::Round(Ammo::Bullet, load);
    let material = stuff.material(None).expect("a core stone");
    pack.add_stack(stuff, material, count);
}

/// Cycling skips the kinds the pack holds none of and comes back to the plain round.
#[test]
fn cycling_picks_the_next_kind_held() {
    let (mut pack, id) = rifle();
    assert!(!cycle(&mut pack, id), "nothing special is held");
    give(&mut pack, Load::Poison, 5);
    give(&mut pack, Load::Shock, 5);
    assert!(cycle(&mut pack, id));
    assert_eq!(pack.gun(id).map(|g| g.pick), Some(Load::Poison));
    assert!(cycle(&mut pack, id));
    assert_eq!(pack.gun(id).map(|g| g.pick), Some(Load::Shock));
    assert!(cycle(&mut pack, id));
    assert_eq!(pack.gun(id).map(|g| g.pick), Some(Load::Plain));
}

/// A reload after a pick loads the kind picked and puts the plain bullets back in the pack.
#[test]
fn a_reload_loads_the_chosen_kind() {
    let (mut pack, id) = rifle();
    give(&mut pack, Load::Piercing, 3);
    assert!(cycle(&mut pack, id));
    assert!(finish_reload(&mut pack, id));
    let gun = pack.gun(id).expect("gun");
    assert_eq!((gun.load, gun.loaded), (Load::Piercing, 3));
    assert_eq!(gun.ammo, Load::Piercing.core());
    assert_eq!(pack.count_of(&Stuff::Bullet(Mineral::Flint)), 2);
    assert_eq!(
        pack.count_of(&Stuff::Round(Ammo::Bullet, Load::Piercing)),
        0
    );
}

/// The load key picks the next kind and starts the reload at once, which loads it when it ends.
#[test]
fn the_load_key_picks_and_reloads() {
    let (mut pack, id) = rifle();
    give(&mut pack, Load::Sleep, 4);
    let mut state = GunState::default();
    tick_reload(&mut pack, &mut state, id, (false, true), 0.0);
    let reload = GunKind::MineralRifle.stats().reload;
    assert_eq!(state.reloading, reload);
    tick_reload(&mut pack, &mut state, id, (false, false), reload + 0.1);
    let gun = pack.gun(id).expect("gun");
    assert_eq!((gun.load, gun.loaded), (Load::Sleep, 4));
}
