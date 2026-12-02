//! Tests of hunts as drawn: hunters close in on the timeline of a hunt, the kill leaves a carcass
//! where it fell, and scavengers come to it.

use bevy::math::DVec3;

use super::lead::{Goal, close_in};
use super::rig::{SEED, kill, planet};
use super::stage::{run, stage, staying};
use super::tune::VISIT_DELAY;
use super::want::{Lead, drawn};
use crate::life::hunt::{Hunt, Outcome};
use crate::life::{Guild, Species};

/// Returns true when `s` eats carcasses, is not the largest animal of the planet, and has a body to
/// draw.
fn scavenges(s: &Species) -> bool {
    !s.boss && matches!(s.role.guild, Guild::Scavenger | Guild::Decomposer) && drawn(s)
}

/// The hunters of a kill are drawn near the kill point as the chase ends, then the carcass lies there,
/// with its visitors once they have had time to come.
#[test]
fn hunts_show_on_the_timeline() {
    let (body, globe, life) = planet(true);
    let life = life.expect("the rig's home planet lives");
    let hunt = kill(&globe, &life, body).expect("a kill near the rig's spots");
    println!("seed {SEED}: a kill at {:.0} s", hunt.outcome_time());
    let mut app = stage(globe, body, hunt.to, hunt.outcome_time() - 3.0);
    run(&mut app, 2.0, 0.1);
    let hunters = staying(&mut app)
        .into_iter()
        .filter(|b| b.lead.key().0 == hunt.hunter);
    assert!(hunters.count() > 0, "no hunter drawn on the chase");
    run(&mut app, VISIT_DELAY as f32 + 6.0, 0.1);
    let beasts = staying(&mut app);
    assert!(
        beasts
            .iter()
            .any(|b| matches!(b.lead, Lead::Carcass { .. })),
        "no carcass after the kill"
    );
    let visits = beasts
        .iter()
        .filter(|b| matches!(b.lead, Lead::Visit { .. }))
        .count();
    let scavengers = life.species.iter().any(scavenges);
    println!("{visits} visitors at the carcass");
    assert!(
        !scavengers || visits > 0,
        "no scavenger came to the carcass"
    );
}

/// Returns a hunt in which herd 7 kills member 2 of herd 9 at unit direction `to`: it stalks from
/// 100 s, chases from 120 s, kills at 130 s and feeds until 190 s.
fn kill_at(to: DVec3) -> Hunt {
    Hunt {
        hunter: 7,
        prey: 9,
        hunter_species: 0,
        prey_species: 1,
        start: 100.0,
        stalk: 20.0,
        chase: 10.0,
        feed: 60.0,
        back: 30.0,
        outcome: Outcome::Kill { slot: 2, at: to },
        from: DVec3::Y,
        to,
    }
}

/// The hunters of a kill close in on it: each is drawn at its own side of the kill, its mouth on it,
/// from the end of the chase and while they feed, where its place in the herd is metres away. The
/// hunters of another herd, and of a hunt the prey gets away from, keep their places.
#[test]
fn the_hunters_of_a_kill_close_in_on_it() {
    let radius = 6.0e6;
    let to = DVec3::new(0.0, 1.0, 1e-5).normalize();
    let hunt = kill_at(to);
    let place = Goal {
        dir: DVec3::new(2e-6, 1.0, 0.0).normalize(),
        flow: DVec3::ZERO,
        excite: 1.0,
    };
    let off = |goal: Goal| goal.dir.distance(to) * radius;
    assert!(off(place) > 50.0, "the place in the herd is on the kill");
    let at =
        |time: f64, hunt: Hunt, id: u64| close_in(place, &[hunt], (id, 3), 1.2, (time, radius));
    assert_eq!(at(119.0, hunt, 7), place, "closed in while it stalks");
    assert!(
        (off(at(130.0, hunt, 7)) - 1.2).abs() < 0.05,
        "not on the kill"
    );
    assert!(
        (off(at(170.0, hunt, 7)) - 1.2).abs() < 0.05,
        "left the kill"
    );
    assert_eq!(at(191.0, hunt, 7), place, "still on the kill after feeding");
    assert_eq!(at(130.0, hunt, 8), place, "another herd closed in");
    let fled = Hunt {
        outcome: Outcome::Escape,
        ..hunt
    };
    assert_eq!(at(130.0, fled, 7), place, "closed in on prey that got away");
    let other = close_in(place, &[hunt], (7, 4), 1.2, (130.0, radius));
    assert!(other.dir.distance(at(130.0, hunt, 7).dir) * radius > 1e-3);
}
