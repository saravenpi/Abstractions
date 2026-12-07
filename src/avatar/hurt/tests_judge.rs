//! Tests of the defence of the robot: the invulnerability of a dodge, the parry window of a guard,
//! a block that spends stamina and breaks without it, and the way of a dodge.

use bevy::prelude::*;

use super::super::strike::stage::{club, knife};
use super::super::strike::tune::PARRY_FLOOR;
use super::super::strike::{Act, Dir, Strike};
use super::dodge::{Dodging, way};
use super::judge::{Defence, Verdict};
use super::take::through;
use crate::avatar::blow::Blow;
use crate::combat::tune::{DODGE_IFRAMES, STAMINA};
use crate::condition::Stamina;
use crate::settings::Combat;

/// A blow from straight ahead of the robot, in the frame of its body.
const AHEAD: Vec3 = Vec3::Z;

/// Returns a blow of `joules` that does not cut.
fn blow(joules: f32) -> Blow {
    Blow {
        at: Vec3::ZERO,
        joules,
        cut: false,
        dir: AHEAD,
        momentum: 0.0,
        by: None,
        kind: crate::combat::Blow::Bite,
        parryable: true,
    }
}

/// Returns the strike of a guard raised `t` seconds ago.
fn guard(t: f32) -> Strike {
    Strike {
        act: Act::Guard(t),
        dir: Dir::Up,
        ..default()
    }
}

/// A blow inside the invulnerability of a dodge passes, one after it lands.
#[test]
fn iframes_avoid_a_hit_in_the_window_and_not_after() {
    let inside = Dodging {
        age: 0.5 * (DODGE_IFRAMES[0] + DODGE_IFRAMES[1]),
    };
    let after = Dodging {
        age: DODGE_IFRAMES[1] + 0.01,
    };
    let dodged = Defence::of(None, None, Some(&inside), 1.0);
    assert_eq!(dodged.verdict(AHEAD), Verdict::Dodged);
    assert_eq!(
        through(&blow(300.0), dodged.verdict(AHEAD), None),
        (0.0, false)
    );
    let late = Defence::of(None, None, Some(&after), 1.0);
    assert_eq!(late.verdict(AHEAD), Verdict::Taken);
}

/// A guard raised inside the parry window parries a blow from ahead, which then harms nothing;
/// raised before it, it blocks; a blow from behind gets past it.
#[test]
fn a_parry_inside_the_window_cancels_damage() {
    let held = club();
    let early = guard(0.5 * held.parry());
    let parry = Defence::of(Some(&early), Some(&held), None, 1.0);
    assert_eq!(parry.verdict(AHEAD), Verdict::Parried);
    assert_eq!(through(&blow(300.0), Verdict::Parried, None), (0.0, false));
    let late = guard(held.parry() + 0.05);
    let block = Defence::of(Some(&late), Some(&held), None, 1.0);
    assert!(matches!(block.verdict(AHEAD), Verdict::Blocked(share) if share > 0.0));
    assert_eq!(parry.verdict(-AHEAD), Verdict::Taken);
    let wide = Defence::of(Some(&late), Some(&held), None, 2.0);
    assert_eq!(wide.verdict(AHEAD), Verdict::Parried);
}

/// On Hard a very light tool still parries over the floor of the window, never a sliver of it.
#[test]
fn a_hard_parry_keeps_its_floor() {
    let held = knife();
    assert!(held.parry() * Combat::Hard.parry() < PARRY_FLOOR);
    let early = guard(0.95 * PARRY_FLOOR);
    let hard = Defence::of(Some(&early), Some(&held), None, Combat::Hard.parry());
    assert_eq!(hard.verdict(AHEAD), Verdict::Parried);
}

/// A block lets through what the guard does not take and spends stamina; with none left the guard
/// breaks and the blow lands in full.
#[test]
fn a_block_spends_stamina_and_breaks_without_it() {
    let mut stamina = Stamina::default();
    let (kept, broke) = through(&blow(200.0), Verdict::Blocked(0.5), Some(&mut stamina));
    assert_eq!((kept, broke), (100.0, false));
    assert!(stamina.now < STAMINA);
    stamina.now = 0.0;
    let (kept, broke) = through(&blow(200.0), Verdict::Blocked(0.5), Some(&mut stamina));
    assert_eq!((kept, broke), (200.0, true));
}

/// Stamina pays for an act while any is left, comes back after its rest, and a robot that ran out
/// is winded and slower until enough is back.
#[test]
fn stamina_is_spent_and_comes_back() {
    let mut stamina = Stamina::default();
    assert!(stamina.spend(STAMINA * 0.9) && stamina.spend(STAMINA * 0.5));
    assert!(stamina.winded && stamina.pace() < 1.0);
    assert!(!stamina.spend(1.0));
    stamina.tick(0.1);
    assert_eq!(stamina.now, 0.0);
    for _ in 0..100 {
        stamina.tick(0.1);
    }
    assert!(stamina.full() && !stamina.winded && stamina.pace() == 1.0);
}

/// A dodge goes the way the keys point against the heading, or ahead along the facing with no
/// key, never back and never in place.
#[test]
fn a_dodge_goes_the_way_of_the_keys() {
    assert!(way((1.0, 0.0), 0.0, 1.0).distance(Vec3::NEG_Z) < 1e-5);
    assert!(way((0.0, 1.0), 0.0, 1.0).distance(Vec3::X) < 1e-5);
    assert!(way((0.0, 0.0), 0.0, 0.0).distance(Vec3::NEG_Z) < 1e-5);
    let turned = way((0.0, 0.0), 0.0, std::f32::consts::FRAC_PI_2);
    assert!(turned.distance(Vec3::NEG_X) < 1e-5, "{turned}");
}
