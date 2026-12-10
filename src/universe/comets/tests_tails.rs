//! Comet tests: comets come back, wake near the star, and point their tails the way physics
//! says.

use bevy::math::DVec3;

use super::super::Universe;
use super::super::units::AU;
use super::tune::{COMETS, DUST_AGE, DUST_BETA};
use super::{Comet, of};

/// Returns the comets of the home systems of a few seeds.
fn comets() -> Vec<Comet> {
    let home = |seed: u64| {
        let u = Universe::new(seed);
        u.comets(u.home().star)
    };
    (1..6).flat_map(home).collect()
}

/// Returns the time in seconds of the comet's perihelion closest after time 0.
fn perihelion(comet: &Comet) -> f64 {
    let o = comet.orbit;
    (std::f64::consts::TAU - o.anomaly) / o.motion
}

/// Every system has its count of comets, the same every time, on closed orbits that come back
/// after one period and reach inside the active zone.
#[test]
fn comets_come_back() {
    let u = Universe::new(3);
    let system = u.system(u.home().star);
    assert_eq!(of(&system), of(&system));
    let count = of(&system).len() as u32;
    assert!((COMETS.0..=COMETS.1).contains(&count));
    for comet in comets() {
        let o = comet.orbit;
        assert!(o.eccentricity > 0.3 && o.eccentricity < 1.0, "{comet:?}");
        let (a, b) = (o.position(1.0e6), o.position(1.0e6 + o.period()));
        assert!(a.distance(b) < 1e-6 * o.axis, "{comet:?}");
        assert!(o.closest() < comet.wake(), "{comet:?}");
    }
}

/// A comet sleeps past 4 AU of a Sun-like star, and wakes more the closer it comes.
#[test]
fn comets_wake_near_their_star() {
    for comet in comets() {
        let peak = perihelion(&comet);
        let far = peak + 0.5 * comet.orbit.period();
        if comet.orbit.position(far).length() > 4.0 * AU * comet.luminosity.sqrt() {
            assert_eq!(comet.activity(far), 0.0, "{comet:?}");
        }
        let near = comet.activity(peak);
        assert!(near > 0.0, "{comet:?}");
        assert!(near > comet.activity(peak + 3.0e6), "{comet:?}");
    }
}

/// The tails grow with activity: never shorter near the star than 3 million seconds later, and
/// none at all while the comet sleeps.
#[test]
fn tails_grow_with_activity() {
    for comet in comets() {
        let peak = perihelion(&comet);
        assert!(comet.reach(peak) >= comet.reach(peak + 3.0e6), "{comet:?}");
        assert!(
            comet.ion_length(peak) >= comet.ion_length(peak + 3.0e6),
            "{comet:?}"
        );
        let far = peak + 0.5 * comet.orbit.period();
        if comet.activity(far) == 0.0 {
            assert_eq!(comet.ion_length(far), 0.0, "{comet:?}");
        }
    }
}

/// The ion tail points exactly away from the star. The dust tail starts outward and falls behind
/// the nucleus around the star, on the plane of the orbit.
#[test]
fn tails_point_where_physics_says() {
    for comet in comets() {
        let time = perihelion(&comet) + 1.0e5;
        let (at, speed) = comet.orbit.state(time);
        let out = at.normalize();
        let ion = comet.ion_tail(time);
        assert!((ion - out).length() < 1e-12, "{comet:?}");
        let young = comet.dust(time, 0.05 * DUST_AGE, DUST_BETA);
        assert!(young.dot(out) > 0.0, "{comet:?}");
        let old = comet.dust(time, DUST_AGE, DUST_BETA);
        let normal = at.cross(speed).normalize();
        assert!(at.cross(at + old).dot(normal) < 0.0, "behind: {comet:?}");
        assert!(
            old.dot(normal).abs() < 1e-3 * old.length(),
            "in plane: {comet:?}"
        );
        assert_eq!(comet.dust(time, 0.0, DUST_BETA), DVec3::ZERO);
    }
}

/// An ion tail grows as its comet nears the star, and has no length while the comet sleeps.
#[test]
fn ion_tail_grows_near_the_star_and_sleeps() {
    for comet in comets() {
        let peak = perihelion(&comet);
        let far = peak + 0.5 * comet.orbit.period();
        assert!(
            comet.ion_length(peak) >= comet.ion_length(peak + 3.0e6),
            "{comet:?}"
        );
        assert!(comet.ion_length(peak) > 0.0, "{comet:?}");
        if comet.activity(far) == 0.0 {
            assert_eq!(comet.ion_length(far), 0.0, "{comet:?}");
        }
    }
}
