//! Tests of the mind among solid things: an animal with a rock between it and its place goes round it
//! and arrives, one shut in on every side gives up instead of pushing, and a herd that meets a rock
//! stays together.

use bevy::math::Vec2;

use super::rig::{DT, Lab, Rock};
use super::tune::{DETOUR, WINDOW};

/// The flat ground of these tests.
fn flat(_: Vec2) -> f32 {
    0.0
}

/// Steps `lab` one frame towards `place` with `rock` in the world: its whiskers feel it, and the
/// collisions push it out of it. Returns how deep it stood in the rock.
fn step(lab: &mut Lab, place: Vec2, rock: Rock) -> f32 {
    lab.whisk(rock);
    lab.step(&Lab::aim(place), &flat);
    lab.collide(rock)
}

/// An animal 12 m from a rock 3 m round, with its place 12 m behind the rock on the same line, is
/// within 2 m of its place after 60 seconds, for 12 individuals, half of them dead on the line where
/// neither side is better. It is never pushed more than 15 cm out of the rock, and while it is on its
/// way it never keeps to one spot, within 5 cm, for longer than the stuck window and one detour.
#[test]
fn a_walker_goes_round_a_rock_to_its_place() {
    let rock: Rock = (Vec2::new(12.0, 0.0), 3.0);
    let goal = Vec2::new(24.0, 0.0);
    for seed in 0..12_u64 {
        let off = [0.0, 0.3 * seed as f32 - 1.5][(seed % 2) as usize];
        let mut lab = Lab::new(seed, Vec2::new(0.0, off));
        let (mut anchor, mut still, mut deepest) = (lab.at(), 0.0_f32, 0.0_f32);
        for _ in 0..(60.0 / DT) as usize {
            deepest = deepest.max(step(&mut lab, goal, rock));
            let moving = lab.at().distance(goal) > 2.0 && !lab.beast.wits.mind.resting();
            if lab.at().distance(anchor) > 0.05 || !moving {
                (anchor, still) = (lab.at(), 0.0);
            }
            still += DT;
            assert!(
                still < WINDOW + DETOUR + 0.5,
                "seed {seed}: it stood {still} s at {anchor} with a place to go to"
            );
        }
        let left = lab.at().distance(goal);
        assert!(
            left < 2.0,
            "seed {seed}: {left} m from its place after 60 s"
        );
        assert!(
            deepest < 0.15,
            "seed {seed}: it walked {deepest} m into the rock"
        );
    }
}

/// An animal whose whiskers feel a wall half a stride off on every side cannot go anywhere: it does not
/// push, it gives its goal up, rests, and tries again later.
#[test]
fn a_walker_shut_in_gives_up_and_rests() {
    let mut lab = Lab::new(3, Vec2::ZERO);
    let aim = Lab::aim(Vec2::new(30.0, 0.0));
    let (mut rested, mut farthest) = (false, 0.0_f32);
    for _ in 0..(20.0 / DT) as usize {
        lab.beast.wits.mind.solid = [0.1; super::ring::SLOTS];
        lab.step(&aim, &flat);
        rested |= lab.beast.wits.mind.resting();
        farthest = farthest.max(lab.at().length());
    }
    assert!(rested, "it never gave up a goal it could not move towards");
    assert!(farthest < 0.5, "it pushed {farthest} m through the walls");
}

/// Prints the species of `lab` and how its root follows its drive, so a run tells what walks the
/// herd.
fn tell(lab: &Lab) {
    let (species, tune) = (&lab.species, lab.beast.motion.tune);
    println!(
        "{}: {} kg, top {} m/s, {} m long, {} m high, root {} Hz damped {}",
        species.name,
        species.history.mass,
        species.history.speed,
        species.body.length,
        species.body.height,
        tune.f,
        tune.zeta
    );
}

/// Six animals whose places move together at four fifths of their top speed past a rock 3 m round on
/// their way all stay within 9 m of their places as they pass it, and are back within 2.5 m of them
/// when the places have stood still for a while: the herd opens round the rock and closes again. The
/// places stop 19 m past the rock. A herd never walks faster than its members can, so one that fell
/// behind at the rock has speed left to catch up.
#[test]
fn a_herd_stays_together_round_a_rock() {
    let rock: Rock = (Vec2::new(25.0, 0.5), 3.0);
    let seat = |k: u64| Vec2::new(-2.5 * (k / 2) as f32, 2.5 * (k % 2) as f32 - 1.25);
    let mut herd: Vec<Lab> = (0..6).map(|k| Lab::new(k, seat(k))).collect();
    tell(&herd[0]);
    let (pace, far) = (0.8 * herd[0].species.history.speed, 44.0);
    let mut worst = 0.0_f32;
    for frame in 0..((far / pace + 8.0) / DT) as usize {
        let lead = Vec2::X * (pace * frame as f32 * DT).min(far);
        let all: Vec<_> = herd
            .iter()
            .map(|l| {
                (
                    l.beast.lead.key(),
                    l.beast.spot.planet(l.beast.motion.root.at),
                    0.3,
                )
            })
            .collect();
        for (k, lab) in herd.iter_mut().enumerate() {
            lab.minds.bodies.clone_from(&all);
            let place = lead + seat(k as u64);
            step(lab, place, rock);
            worst = worst.max(lab.at().distance(place));
        }
    }
    assert!(worst < 9.0, "a member fell {worst} m behind its place");
    for (k, lab) in herd.iter().enumerate() {
        let left = lab.at().distance(Vec2::X * far + seat(k as u64));
        assert!(left < 2.5, "member {k} ended {left} m from its place");
    }
}
