//! Tests that a stomp, a charge and a spit strike and start only where the body is: a stomp treads on
//! a robot beside a forefoot and not on one behind the animal, a charge rams a robot on its nose and
//! not one behind it, and the spit leaves from the head.

use bevy::math::Vec3;

use super::boss_acts::{forefeet, muzzle, treads};
use super::boss_charge::rams;
use super::boss_mind::BossSpecial;
use super::kinds::Kind;
use super::limbs::Broken;
use super::touch::{Rod, carries, rod};
use crate::fauna::motion::Motion;
use crate::fauna::rig::planet;
use crate::life::Species;
use crate::life::body::PartKind;
use crate::player::BODY_RADIUS;

/// Returns the first species of the rig's planet whose body can stomp, so it walks on front legs.
fn stomper() -> Species {
    let (_, _, life) = planet(true);
    let life = life.expect("living planet");
    let whole = Broken::default();
    let fits = |s: &&Species| BossSpecial::Stomp.can(s, whole);
    life.species.iter().find(fits).expect("a walker").clone()
}

/// Returns the rods of the parts of `species` that `pick` keeps, as `motion` draws them.
fn rods(species: &Species, motion: &Motion, pick: impl Fn(usize) -> bool) -> Vec<Rod> {
    let body = &species.body;
    let pose = motion.pose(body);
    let parts = body.parts.iter().zip(pose).enumerate();
    let kept = parts.filter(|(i, _)| pick(*i));
    kept.map(|(_, (part, placed))| rod(part, placed)).collect()
}

/// A stomp treads on a robot whose skin is on the lowest end of a front leg, and not on a robot three
/// body lengths behind the animal, nor through a leg that is broken.
#[test]
fn a_stomp_strikes_only_where_a_forefoot_is() {
    let species = stomper();
    let body = &species.body;
    let motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 7);
    let legs = rods(&species, &motion, |i| carries(Kind::Swipe, body, i));
    let ends = legs
        .iter()
        .flat_map(|r| [(r.from, r.radius), (r.to, r.radius)]);
    let (foot, thick) = ends
        .min_by(|a, b| a.0.y.total_cmp(&b.0.y))
        .expect("a front leg");
    let beside = foot + Vec3::X * (thick + BODY_RADIUS);
    let whole = Broken::default();
    assert!(treads(&motion, body, whole, beside), "beside the foot");
    let behind = Vec3::Z * 3.0 * body.length;
    assert!(!treads(&motion, body, whole, behind), "behind the animal");
    assert!(
        !treads(&motion, body, Broken(u64::MAX), beside),
        "broken legs"
    );
}

/// A charge rams a robot whose skin is on the foremost end of the head, the horns or the chest, and
/// neither one a metre past it nor one behind the animal.
#[test]
fn a_charge_strikes_only_where_the_head_end_is() {
    let species = stomper();
    let body = &species.body;
    let motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 7);
    let fronts = rods(&species, &motion, |i| carries(Kind::Charge, body, i));
    let ends = fronts
        .iter()
        .flat_map(|r| [(r.from, r.radius), (r.to, r.radius)]);
    let (nose, thick) = ends
        .max_by(|a, b| (a.1 - a.0.z).total_cmp(&(b.1 - b.0.z)))
        .expect("a head end");
    let on = nose + Vec3::NEG_Z * (thick + BODY_RADIUS);
    let whole = Broken::default();
    assert!(rams(&motion, body, whole, on), "on the nose");
    assert!(
        !rams(&motion, body, whole, on + Vec3::NEG_Z),
        "a metre past"
    );
    let behind = Vec3::Z * 3.0 * body.length;
    assert!(!rams(&motion, body, whole, behind), "behind the animal");
}

/// The spit leaves from the head, and the ring of a stomp starts between the front feet, where they
/// stand, not under the middle of the body.
#[test]
fn the_spit_leaves_the_head_and_the_ring_the_forefeet() {
    let species = stomper();
    let body = &species.body;
    let motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 7);
    let mouth = muzzle(&motion, body);
    if body.parts.iter().any(|p| p.kind == PartKind::Head) {
        let heads = rods(&species, &motion, |i| body.parts[i].kind == PartKind::Head);
        let near = |r: &Rod| mouth.distance(r.from).min(mouth.distance(r.to)) <= r.radius + 1e-3;
        assert!(heads.iter().any(near), "the mouth is off the head: {mouth}");
    }
    let feet = forefeet(&motion, body);
    let front = body.legs.iter().filter(|leg| leg.rank == 0);
    let rests: Vec<Vec3> = front.map(|leg| leg.rest).collect();
    let middle = rests.iter().sum::<Vec3>() / rests.len() as f32;
    assert!(feet.distance(middle) < 1e-3, "the ring starts at {feet}");
}
