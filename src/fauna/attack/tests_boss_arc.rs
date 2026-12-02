//! Tests of the flight of a glob of spit: with no air it is a parabola under the gravity of the
//! planet and comes down where it was aimed, air slows it and the aim allows for that, a hill in its
//! way stops it, and it strikes only what its ball touches.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::boss_arc::{aimed, flight, fly, force, hits, lob, muzzle_speed, range};
use crate::life::blood::drag;
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// Returns the height of level ground at sea level.
fn level(_: Vec2) -> f32 {
    0.0
}

/// A glob thrown at a place with no air comes down on it: its height after the time it takes to fly
/// there is the height of the place. A place out of range gets the 45 degree throw.
#[test]
fn a_glob_thrown_with_no_air_comes_down_where_it_was_aimed() {
    let (from, to) = (Vec3::new(0.0, 9.0, 0.0), Vec3::new(30.0, 1.0, -18.0));
    let (gravity, speed) = (11.0, 26.0);
    let vel = lob(from, to, gravity, speed);
    assert!(
        (vel.length() - speed).abs() < 1e-3,
        "it leaves at its speed"
    );
    let secs = (to - from).xz().length() / vel.xz().length();
    let lands = from + vel * secs - Vec3::Y * 0.5 * gravity * secs * secs;
    assert!(lands.distance(to) < 5e-2, "landed {lands}, aimed {to}");
    let far = from + Vec3::X * 10.0 * speed * speed / gravity;
    let short = lob(from, far, gravity, speed);
    assert!((short.y - short.xz().length()).abs() < 1e-3, "45 degrees");
}

/// With no air the arc is ballistic: the speed along the ground never changes and the speed upward
/// falls by the gravity each second.
#[test]
fn a_glob_follows_a_ballistic_arc() {
    let (gravity, dt) = (9.0, 0.01);
    let start = Vec3::new(12.0, 8.0, -5.0);
    let (mut at, mut vel) = (Vec3::ZERO, start);
    for _ in 0..100 {
        (at, vel) = fly(at, vel, (gravity, 0.0), dt);
    }
    assert!((vel.xz() - start.xz()).length() < 1e-3, "{vel}");
    assert!((vel.y - (start.y - gravity)).abs() < 1e-3, "{vel}");
    assert!((at.xz() - start.xz()).length() < 1e-2, "{at}");
    assert!((at.y - (start.y - 0.5 * gravity)).abs() < 0.1, "{at}");
}

/// Thick air slows a small glob, so the throw for no air falls short; the aim that allows for the air
/// lands much nearer the place.
#[test]
fn air_slows_a_glob_and_the_aim_allows_for_it() {
    let (from, to) = (Vec3::new(0.0, 3.0, 0.0), Vec3::new(35.0, 0.0, 0.0));
    let (gravity, speed) = (10.0, 26.0);
    let air = (gravity, drag(0.1, 3.0));
    let miss = |vel: Vec3| (flight(from, vel, air, &level) - to).xz().length();
    let plain = lob(from, to, gravity, speed);
    let clear = flight(from, plain, (gravity, 0.0), &level);
    let slowed = flight(from, plain, air, &level);
    assert!(
        slowed.x < clear.x - 1.0,
        "air took nothing: {slowed} {clear}"
    );
    let fixed = miss(aimed(from, to, air, speed));
    assert!(
        fixed < 0.5 * miss(plain),
        "{fixed} m off, {} m",
        miss(plain)
    );
}

/// A glob stops on the ground it meets: a wall of rock in its way stops it there, and without the
/// wall it flies on to where it was aimed.
#[test]
fn a_glob_stops_at_the_terrain_in_its_way() {
    let (from, to) = (Vec3::new(0.0, 2.0, 0.0), Vec3::new(30.0, 0.0, 0.0));
    let vel = lob(from, to, 10.0, 26.0);
    let wall = |at: Vec2| {
        if at.x > 10.0 && at.x < 12.0 {
            50.0
        } else {
            0.0
        }
    };
    let stopped = flight(from, vel, (10.0, 0.0), &wall);
    assert!(stopped.x > 10.0 && stopped.x < 12.0, "stopped at {stopped}");
    let open = flight(from, vel, (10.0, 0.0), &level);
    assert!(open.x > 28.0 && open.y <= 0.0, "landed at {open}");
}

/// The ball of a glob strikes a robot it flies through, and neither one standing a metre to the side
/// of its way nor one a metre under it.
#[test]
fn a_glob_strikes_only_what_its_ball_touches() {
    let radius = 0.2;
    let flown = (Vec3::new(-2.0, 1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));
    assert!(hits(flown, Vec3::new(0.0, 1.0, 0.0), radius));
    let aside = radius + BODY_RADIUS + 1.0;
    assert!(!hits(flown, Vec3::new(0.0, 1.0, aside), radius));
    let over = 0.5 * BODY_LENGTH + BODY_RADIUS + radius + 1.0;
    assert!(!hits(flown, Vec3::new(0.0, 1.0 - over, 0.0), radius));
}

/// A larger animal spits faster and farther, and a larger or faster glob lands harder.
#[test]
fn a_spit_grows_with_the_animal_that_throws_it() {
    assert!(muzzle_speed(12.0, 10.0) > muzzle_speed(3.0, 10.0));
    assert!(range(12.0) > range(3.0));
    let speed = muzzle_speed(12.0, 10.0);
    assert!((speed * speed / 10.0 - range(12.0)).abs() < 1e-2);
    let (soft, hard) = (force(0.1, 10.0), force(0.2, 10.0));
    assert!(hard.0 > soft.0 && hard.1 > soft.1);
    assert!(force(0.2, 20.0).0 > 3.9 * hard.0);
}
