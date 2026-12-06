//! Tests of the impacts of rounds: every surface throws its own flecks from the point struck, out
//! of the surface, and the rounds of the other players show theirs too.

use bevy::prelude::*;

use super::tune::OFF;
use super::{Impact, Struck, dust, ending, flecks};
use crate::craft::gun::{BulletTracer, Load};
use crate::craft::matter::Mineral;
use crate::effects::Shock;

/// Every kind of surface a round can strike, with the colours a world would give it.
const SURFACES: [Struck; 6] = [
    Struck::Rock([0.4, 0.38, 0.35]),
    Struck::Soil([0.3, 0.22, 0.14]),
    Struck::Wood,
    Struck::Water,
    Struck::Flesh([0.5, 0.04, 0.03]),
    Struck::Metal,
];

/// Returns a round flying level ahead at 300 metres per second, fired on this machine or replayed
/// from another player.
fn round(local: bool) -> BulletTracer {
    BulletTracer {
        prev: Vec3::ZERO,
        pos: Vec3::ZERO,
        vel: Vec3::new(0.0, -30.0, -300.0),
        life: 1.0,
        damage: 10.0,
        ammo: Mineral::Basalt,
        load: Load::Plain,
        shooter: None,
        blast: 0.0,
        drop: 4.5,
        range: 25.0,
        flown: 0.0,
        local,
    }
}

/// Returns an impact on `struck` at a point on a wall that faces the round.
fn on(struck: Struck) -> Impact {
    Impact {
        at: Vec3::new(3.0, 1.0, -20.0),
        normal: Vec3::Z,
        way: Vec3::new(0.0, -0.1, -1.0).normalize(),
        struck,
    }
}

/// Every surface throws flecks, all from the point struck and out of the surface, none faster than a
/// round would throw them.
#[test]
fn every_surface_throws_its_flecks_from_the_point_struck() {
    for struck in SURFACES {
        let impact = on(struck);
        let thrown: Vec<_> = flecks(&impact, 7).collect();
        assert!(thrown.len() >= 3, "{struck:?} throws {}", thrown.len());
        for fling in thrown {
            let off = fling.at.distance(impact.at);
            assert!(off <= OFF + 1e-4, "{struck:?} starts {off} m off");
            assert!(
                fling.velocity.dot(impact.normal) > 0.0,
                "{struck:?} flies into the wall"
            );
            assert!(
                fling.velocity.length() < 12.0,
                "{struck:?}: {}",
                fling.velocity
            );
        }
    }
}

/// Each surface looks its own: sparks glow on metal and rock, the flecks of soil and flesh take the
/// colour of the ground and of the blood, water and blood shine wet.
#[test]
fn each_surface_throws_its_own_look() {
    let glows = |struck| flecks(&on(struck), 3).any(|f| f.colour.iter().any(|c| *c > 1.0));
    assert!(glows(Struck::Metal) && glows(Struck::Rock([0.4; 3])));
    assert!(!glows(Struck::Soil([0.3; 3])) && !glows(Struck::Wood));
    let soil = [0.31, 0.2, 0.1];
    assert!(flecks(&on(Struck::Soil(soil)), 3).all(|f| f.colour == soil));
    let blood = [0.5, 0.04, 0.03];
    assert!(flecks(&on(Struck::Flesh(blood)), 3).all(|f| f.colour == blood && f.wet));
    assert!(flecks(&on(Struck::Water), 3).all(|f| f.wet));
}

/// Rock, soil and wood raise dust and water a splash, at the point struck; an animal and metal raise
/// none.
#[test]
fn dust_and_splash_rise_where_the_round_struck() {
    for struck in SURFACES {
        let impact = on(struck);
        let raised = dust(&impact);
        match struck {
            Struck::Flesh(_) | Struck::Metal => assert!(raised.is_none(), "{struck:?}"),
            _ => {
                let quake = raised.expect("dust or splash");
                assert_eq!((quake.at, quake.up), (impact.at, impact.normal));
                let splash = quake.shock == Shock::Splash;
                assert_eq!(splash, struck == Struck::Water, "{struck:?}");
            }
        }
    }
}

/// A round shows its impact where it struck whether this machine fired it or another player did:
/// on the animal before the wall behind it, on the wall else, and the normal always faces the round.
#[test]
fn every_round_shows_its_impact_fired_here_or_replayed() {
    let wall = (Vec3::new(0.0, 0.0, -30.0), Vec3::NEG_Z, Struck::Metal);
    let animal = (Vec3::new(0.0, 0.0, -12.0), Struck::Flesh([0.5, 0.0, 0.0]));
    for local in [true, false] {
        let tracer = round(local);
        let on_wall = ending(&tracer, None, Some(wall)).expect("an impact on the wall");
        assert_eq!((on_wall.at, on_wall.struck), (wall.0, Struck::Metal));
        assert!(
            on_wall.normal.dot(on_wall.way) < 0.0,
            "the normal faces the round"
        );
        let on_animal = ending(&tracer, Some(animal), Some(wall)).expect("an impact on the animal");
        assert_eq!((on_animal.at, on_animal.struck), animal);
        assert!(ending(&tracer, None, None).is_none());
    }
}

/// The same impact throws the same flecks, so every machine draws one impact alike.
#[test]
fn the_same_impact_throws_the_same_flecks() {
    let impact = on(Struck::Soil([0.3; 3]));
    let a: Vec<_> = flecks(&impact, 11).collect();
    let b: Vec<_> = flecks(&impact, 11).collect();
    assert_eq!(a, b);
}
