//! Tests of the beat of the six attacks of the largest animal: it winds up within its windows, an attack
//! harms only in its strike, the body makes the gesture of each, a charge turns no faster than its
//! feet grip, and the dust it all throws up stays within the pool of flecks.

use bevy::math::Vec3;

use super::boss_charge::{quicken, slow, steer, turn_limit};
use super::boss_dust::{Burst, count, fleck};
use super::boss_mind::{Beat, BossMind, BossSpecial};
use super::fight::tune::{BIG_WIND, GRIT};
use super::tune::{FLECKS, GRIP, HEAD_DOWN, SWELL, TURN_MOST};
use crate::effects::FLECK_SLOTS;
use crate::fauna::motion::brace::Brace;
use crate::fauna::rig::planet;

/// Every attack.
const ALL: [BossSpecial; 9] = BossSpecial::ORDER;

/// The big attacks, which may wind up for as long as [`BIG_WIND`].
const BIG: [BossSpecial; 3] = [BossSpecial::Stomp, BossSpecial::Quake, BossSpecial::Crush];

/// A beat of one second of wind-up, 0.3 s of strike and 0.8 s of rest.
const BEAT: Beat = Beat {
    wind: 1.0,
    strike: 0.3,
    rest: 0.8,
    echo: 0.0,
};

/// The largest animal is a real fight on every world: its charge, its spit, its roar and its pounce
/// wind up within 0.4 to 0.7 s, its stomp and its quake, its big attacks, within [`BIG_WIND`],
/// however large it is and however weak the gravity; a smaller body never winds up longer; and each
/// attack leaves a rest a player can punish. Before 0.14 a large body on a light world wound up for 2.2 to 2.4 s.
#[test]
fn the_largest_animal_winds_up_within_its_windows() {
    let (_, globe, life) = planet(true);
    let life = life.expect("living planet");
    let large = life
        .species
        .iter()
        .find(|s| s.boss)
        .expect("a largest animal");
    let mut small = large.clone();
    small.body.length = 0.1 * large.body.length;
    for gravity in [3.0, globe.gravity() as f32, 25.0] {
        for special in ALL {
            let (heavy, light) = (special.beat(large, gravity), special.beat(&small, gravity));
            let most = if BIG.contains(&special) {
                BIG_WIND
            } else {
                0.7
            };
            assert!(
                (0.4..=most).contains(&heavy.wind),
                "{special:?} at {gravity}: {heavy:?}"
            );
            assert!(light.wind <= heavy.wind, "{special:?}: {light:?} {heavy:?}");
            assert!(heavy.strike > 0.05 && heavy.rest >= 0.45, "{heavy:?}");
            assert!((heavy.length() - heavy.wind - heavy.strike - heavy.rest).abs() < 1e-5);
            let relaxed = heavy.paced(GRIT[0]);
            assert!(relaxed.wind > heavy.wind && relaxed.rest == heavy.rest);
        }
    }
}

/// An attack harms only in its strike: not in the wind-up, not in the rest. The bar names the attack
/// only while it winds up.
#[test]
fn an_attack_strikes_only_in_its_strike_window() {
    assert!(!BEAT.striking(0.0) && !BEAT.striking(0.99), "the wind-up");
    assert!(BEAT.striking(1.0) && BEAT.striking(1.29), "the strike");
    assert!(!BEAT.striking(1.31) && !BEAT.striking(2.0), "the rest");
    let mut mind = BossMind::new();
    mind.begin(BossSpecial::Stomp, Vec3::NEG_Z, BEAT);
    mind.timer = 0.5;
    assert_eq!(mind.winding().map(BossSpecial::label), Some("Stomp"));
    mind.timer = 1.1;
    assert!(mind.winding().is_none());
    assert!(!mind.landed && !mind.sent);
}

/// The body makes the gesture of each attack: it rears with its forefeet up and sets them down as it
/// strikes, lowers its head, scrapes one forefoot and keeps the head down for the run, and draws a
/// breath with its mouth open before it spits. After the rest it stands at ease.
#[test]
fn the_body_makes_the_gesture_of_each_attack() {
    let held = |special: BossSpecial, t: f32| special.brace(&BEAT, t, 10.0);
    let reared = held(BossSpecial::Stomp, 1.0);
    assert!(reared.pitch > 0.0 && reared.lift > 0.0, "{reared:?}");
    assert_eq!(
        held(BossSpecial::Stomp, 1.31).lift,
        0.0,
        "the feet are down"
    );
    let scraping = held(BossSpecial::Charge, 0.125);
    assert!(scraping.lift > 0.0 && scraping.only == 1, "{scraping:?}");
    assert!(held(BossSpecial::Charge, 1.0).neck < 0.0);
    let running = held(BossSpecial::Charge, 1.15);
    assert!((running.neck + HEAD_DOWN).abs() < 1e-6 && running.lift == 0.0);
    let breath = held(BossSpecial::Spit, 1.0);
    assert!((breath.swell - SWELL).abs() < 1e-6 && breath.gape > 0.99);
    assert!(held(BossSpecial::Spit, 0.5).swell < breath.swell);
    for special in ALL {
        assert_eq!(held(special, 0.0), Brace::default(), "{special:?} starts");
        assert_eq!(held(special, 2.2), Brace::default(), "{special:?} ends");
    }
}

/// A charge cannot turn faster than its limit: one step turns the way by the limit at most, toward
/// the robot, and a whole run toward a robot at its side never turns faster than its feet grip at the
/// speed it has.
#[test]
fn a_charge_cannot_turn_faster_than_its_limit() {
    let turned = steer(Vec3::NEG_Z, Vec3::X, 0.1);
    assert!((turned.angle_between(Vec3::NEG_Z) - 0.1).abs() < 1e-4);
    assert!(turned.x > 0.0 && (turned.length() - 1.0).abs() < 1e-5);
    assert!(steer(Vec3::NEG_Z, Vec3::X, 9.0).distance(Vec3::X) < 1e-5);
    assert!((turn_limit(20.0, 10.0) - GRIP * 10.0 / 20.0).abs() < 1e-6);
    assert!(turn_limit(40.0, 10.0) < turn_limit(20.0, 10.0));
    assert_eq!(turn_limit(0.0, 10.0), TURN_MOST);
    let (gravity, dt, top) = (10.0, 1.0 / 30.0, 18.0);
    let (mut way, mut pace) = (Vec3::NEG_Z, 0.0);
    for _ in 0..100 {
        let most = turn_limit(pace, gravity) * dt;
        let next = steer(way, Vec3::X, most);
        assert!(next.angle_between(way) <= most + 1e-4);
        assert!(most <= TURN_MOST * dt + 1e-6);
        (way, pace) = (next, quicken(pace, top, gravity, dt));
    }
    assert!((pace - top).abs() < 1e-4, "it reached its top speed");
}

/// A body gains and loses speed only as fast as its feet grip: it neither starts at full speed nor
/// stops dead, and braking never turns it back.
#[test]
fn a_body_gains_and_loses_speed_as_its_feet_grip() {
    assert!((quicken(0.0, 10.0, 10.0, 0.5) - GRIP * 5.0).abs() < 1e-5);
    assert_eq!(quicken(9.9, 10.0, 10.0, 0.5), 10.0);
    let braked = slow(Vec3::X * 6.0, 10.0, 0.5);
    assert!((braked.x - (6.0 - GRIP * 5.0)).abs() < 1e-5 && braked.y == 0.0);
    assert_eq!(slow(Vec3::X * 6.0, 10.0, 5.0), Vec3::ZERO);
    assert_eq!(slow(Vec3::ZERO, 10.0, 0.5), Vec3::ZERO);
}

/// The dust stays within its budget: the most two animals throw at once is under three quarters of the pool
/// of flecks, a third of it with less motion asked, and every fleck leaves upward and outward, no
/// larger and no faster than its burst.
#[test]
fn the_dust_stays_within_the_pool_of_flecks() {
    let most = 2 * (FLECKS.0 + FLECKS.1 + 5 * FLECKS.2);
    assert!(most <= FLECK_SLOTS / 2 + FLECK_SLOTS / 4, "{most} flecks");
    assert_eq!(count(FLECKS.0, true), FLECKS.0 / 3);
    assert_eq!(count(FLECKS.0, false), FLECKS.0);
    let burst = Burst {
        at: Vec3::new(3.0, 1.0, -2.0),
        up: Vec3::Y,
        speed: 5.0,
        radius: 0.05,
        colour: [0.4, 0.3, 0.2],
        wet: false,
    };
    for i in 0..FLECKS.0 {
        let thrown = fleck(&burst, (i, FLECKS.0));
        assert!(thrown.velocity.y > 0.0 && thrown.velocity.length() <= burst.speed + 1e-4);
        assert!(thrown.radius <= burst.radius + 1e-6 && thrown.colour == burst.colour);
        assert!(thrown.at.distance(burst.at) < 1.0 && thrown.tag.is_none());
    }
}
