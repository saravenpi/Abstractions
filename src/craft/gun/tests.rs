//! Unit tests for firearm ballistics energy, reload preference, firing wear, ADS blend math, the
//! recoil spring and the bevelled bars of the gun meshes.

use bevy::prelude::*;

use super::ads::{ads_fov_scale, ads_step, step_recoil};
use super::ballistics::bullet_energy;
use super::mesh::push_bar;
use super::reload::{consume_round, finish_reload};
use super::{Gun, GunKind, GunState};
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};

/// Bullet impact energy scales with chassis damage and bullet mineral density.
#[test]
fn bullet_energy_scales_with_damage_and_density() {
    let pistol_flint = bullet_energy(GunKind::FlintlockPistol.stats().damage, Mineral::Flint);
    assert!((pistol_flint - 83.6).abs() < 1.0, "{pistol_flint}");
    let rifle_basalt = bullet_energy(GunKind::MineralRifle.stats().damage, Mineral::Basalt);
    assert!(rifle_basalt >= 170.0, "{rifle_basalt}");
    let rifle_copper = bullet_energy(GunKind::MineralRifle.stats().damage, Mineral::Copper);
    assert!(rifle_copper > rifle_basalt);
    let pistol_ice = bullet_energy(GunKind::FlintlockPistol.stats().damage, Mineral::Ice);
    assert!(pistol_ice < pistol_flint);
}

/// Reloading prefers the chambered mineral and falls back to other bullets in pack order.
#[test]
fn reload_prefers_chambered_mineral_and_consumes_pack() {
    let mut pack = Pack::default();
    let id = pack
        .keep_gun(GunKind::MineralRifle, Mineral::Ironstone)
        .expect("gun slot");
    let gun = pack.gun_mut(id).expect("gun");
    gun.loaded = 1;
    gun.ammo = Some(Mineral::Flint);
    pack.add_stack(Stuff::Bullet(Mineral::Flint), Mineral::Flint.material(), 2);
    pack.add_stack(
        Stuff::Bullet(Mineral::Copper),
        Mineral::Copper.material(),
        5,
    );
    assert!(finish_reload(&mut pack, id));
    let gun = pack.gun(id).expect("gun");
    assert_eq!(gun.loaded, 3);
    assert_eq!(gun.ammo, Some(Mineral::Flint));
    assert_eq!(pack.count_of(&Stuff::Bullet(Mineral::Flint)), 0);
    assert_eq!(pack.count_of(&Stuff::Bullet(Mineral::Copper)), 5);

    assert!(finish_reload(&mut pack, id));
    let gun = pack.gun(id).expect("gun");
    assert_eq!(gun.loaded, 4);
    assert_eq!(gun.ammo, Some(Mineral::Copper));
    assert_eq!(pack.count_of(&Stuff::Bullet(Mineral::Copper)), 4);
}

/// Firing consumes one round, clears ammo when empty, bumps wear, and sets cooldown and recoil.
#[test]
fn firing_decrements_ammo_clears_when_empty_and_adds_wear() {
    let mut gun = Gun::new(0, GunKind::FlintlockPistol, Mineral::Basalt);
    gun.loaded = 1;
    gun.ammo = Some(Mineral::Quartz);
    let mut state = GunState::default();
    let fired = consume_round(&mut gun, &mut state);
    assert_eq!(
        fired,
        Some((GunKind::FlintlockPistol, Mineral::Basalt, Mineral::Quartz))
    );
    assert_eq!(gun.loaded, 0);
    assert_eq!(gun.ammo, None);
    assert!((gun.wear - 0.015).abs() < 1.0e-6);
    assert!(state.cooldown > 0.0 && state.recoil > 0.0);
    assert!(consume_round(&mut gun, &mut state).is_none());
}

/// ADS blend smooths toward target and scales rifle FOV tighter than pistol FOV.
#[test]
fn ads_blend_and_fov_scale_math() {
    assert!((ads_fov_scale(0.0, GunKind::MineralRifle) - 1.0).abs() < 1.0e-6);
    assert!((ads_fov_scale(1.0, GunKind::MineralRifle) - 0.62).abs() < 1.0e-6);
    assert!((ads_fov_scale(1.0, GunKind::FlintlockPistol) - 0.78).abs() < 1.0e-6);
    let up = ads_step(0.0, true, 0.1);
    assert!(up > 0.0 && up < 1.0, "{up}");
    let down = ads_step(1.0, false, 0.1);
    assert!(down > 0.0 && down < 1.0, "{down}");
}

/// The recoil spring of the hardest gun climbs at a burst of three shots, never past its bound,
/// and comes back to rest within a second, whatever the frame rate.
#[test]
fn recoil_returns_to_rest() {
    let kick = GunKind::Launcher.stats().kick;
    for fps in [30.0_f32, 60.0, 144.0] {
        let mut state = GunState::default();
        for _ in 0..3 {
            state.recoil_vel += 2.6 * kick;
            state.recoil = (state.recoil + 0.35 * kick).min(1.2);
        }
        for _ in 0..fps as usize {
            step_recoil(&mut state, 1.0 / fps);
            assert!(
                (-0.15..=1.5).contains(&state.recoil),
                "{fps} fps: {state:?}"
            );
        }
        let still = state.recoil.abs() < 1e-3 && state.recoil_vel.abs() < 1e-2;
        assert!(still, "{fps} fps: still kicking {state:?}");
    }
}

/// A bevelled bar is 28 triangles, all facing out of its middle and inside its corners.
#[test]
fn a_bevelled_bar_faces_out() {
    let (lo, hi) = (Vec3::new(-0.02, -0.03, -0.2), Vec3::new(0.02, 0.03, 0.1));
    let mut tris = Vec::new();
    push_bar(&mut tris, [lo, hi], 0.008, [0.5; 3]);
    assert_eq!(tris.len(), 28);
    let middle = (lo + hi) / 2.0;
    for tri in tris {
        let [a, b, c] = tri.v;
        let out = (b - a).cross(c - a);
        assert!(
            out.dot((a + b + c) / 3.0 - middle) > 0.0,
            "{tri:?} faces in"
        );
        let inside = |v: &Vec3| v.cmpge(lo - 1e-6).all() && v.cmple(hi + 1e-6).all();
        assert!(tri.v.iter().all(inside), "{tri:?} leaves the box");
    }
}
