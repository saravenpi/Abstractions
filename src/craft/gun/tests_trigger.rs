//! Trigger, ammunition and blast tests of the guns of the 0.14 catalogue: draws and charges, bursts,
//! the cone of fire, rounds from cells, shells and sticks, and the fall of a blast.

use super::blast::blast_blow;
use super::reload::{consume_round, find_ammo, finish_reload};
use super::trigger::{Finger, cone, power, pull};
use super::{Ammo, Gun, GunKind, GunState, KINDS};
use crate::craft::Pack;
use crate::craft::matter::{ChargeKind, Mineral, Stuff, WoodKind};

/// A held trigger on a ready gun.
const HELD: Finger = Finger {
    down: true,
    pulled: false,
    ready: true,
};

/// A bow drawn too briefly fires nothing; a longer draw fires harder, up to full power.
#[test]
fn a_draw_builds_power_and_fires_on_release() {
    assert_eq!(power(0.1, 1.0), None);
    let weak = power(0.3, 1.0).expect("a weak shot");
    let full = power(2.0, 1.0).expect("a full shot");
    assert!(weak < full && (full - 1.0).abs() < 1.0e-6);
    let stats = GunKind::Bow.stats();
    let mut state = GunState::default();
    for _ in 0..60 {
        assert_eq!(pull(&mut state, &stats, HELD, 1.0 / 60.0), None);
    }
    let shot = pull(&mut state, &stats, Finger::default(), 1.0 / 60.0);
    assert!(shot.is_some_and(|p| p > 0.9), "{shot:?}");
    assert_eq!(state.charge, 0.0);
}

/// One pull of the burst carbine fires its whole burst, one round per cycle, then stops.
#[test]
fn a_burst_fires_its_rounds_on_one_pull() {
    let stats = GunKind::BurstCarbine.stats();
    let mut gun = Gun::new(0, GunKind::BurstCarbine, Mineral::Ironstone);
    gun.loaded = stats.capacity;
    let mut state = GunState::default();
    let mut fired = 0;
    for frame in 0..120 {
        let finger = Finger {
            down: frame == 0,
            pulled: frame == 0,
            ready: true,
        };
        let shot = pull(&mut state, &stats, finger, 1.0 / 60.0);
        if shot.is_some() && consume_round(&mut gun, &mut state).is_some() {
            fired += 1;
        }
        state.cooldown = (state.cooldown - 1.0 / 60.0).max(0.0);
    }
    assert_eq!(fired, usize::from(stats.burst));
    assert_eq!(gun.loaded, stats.capacity - stats.burst);
}

/// Aiming closes the cone of a rifle fully and of a shotgun only partly; wear widens both.
#[test]
fn aiming_closes_the_cone() {
    let rifle = GunKind::MineralRifle.stats();
    let shotgun = GunKind::Shotgun.stats();
    assert!(cone(&rifle, 1.0, 0.0) < 1.0e-6);
    assert!(cone(&shotgun, 1.0, 0.0) > shotgun.spread * 0.4);
    assert!(cone(&shotgun, 0.0, 0.0) > cone(&rifle, 0.0, 0.0));
    assert!(cone(&rifle, 1.0, 1.0) > cone(&rifle, 1.0, 0.0));
}

/// Each gun loads its own round: cells of crystal, brimstone shells, sticks for arrows.
#[test]
fn every_gun_loads_its_own_round() {
    let mut pack = Pack::default();
    pack.add_stack(
        Stuff::Mineral(Mineral::Quartz),
        Mineral::Quartz.material(),
        5,
    );
    let powder = Stuff::Charge(ChargeKind::BrimstonePowder);
    pack.add_stack(powder, ChargeKind::BrimstonePowder.material(), 3);
    pack.add_stack(Stuff::Wood(WoodKind::Stick), WoodKind::Stick.material(), 4);
    assert_eq!(find_ammo(&pack, Ammo::Cell, None), Some(Mineral::Quartz));
    assert_eq!(
        find_ammo(&pack, Ammo::Shell, None),
        Some(Mineral::Brimstone)
    );
    assert_eq!(find_ammo(&pack, Ammo::Arrow, None), Some(Mineral::Flint));
    assert_eq!(find_ammo(&pack, Ammo::Bullet, None), None);
    let id = pack
        .keep_gun(GunKind::ChargeBeam, Mineral::Osmium)
        .expect("gun slot");
    assert!(finish_reload(&mut pack, id));
    assert_eq!(pack.gun(id).map(|gun| gun.loaded), Some(3));
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Quartz)), 2);
    for kind in KINDS {
        assert!(!kind.stats().ammo.minerals().is_empty(), "{kind:?}");
    }
}

/// A blast is strongest at its heart and fades to nothing at its edge; the burst of an explosive
/// bullet carries a share of a shell's.
#[test]
fn a_blast_fades_with_distance() {
    let shell = super::Load::Plain;
    let heart = blast_blow(0.0, 3.5, shell).energy;
    let half = blast_blow(1.75, 3.5, shell).energy;
    assert!(heart > half && half > 0.0);
    assert_eq!(blast_blow(3.5, 3.5, shell).energy, 0.0);
    assert_eq!(blast_blow(9.0, 3.5, shell).energy, 0.0);
    let bullet = blast_blow(0.0, 1.5, super::Load::Explosive).energy;
    assert!(bullet > 0.0 && bullet < heart);
}
