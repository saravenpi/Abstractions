//! Tests of the lofted trunk as a solid: its distance is negative inside and positive outside each
//! station, runs on between stations and across its caps without a jump, its caps close it at the ends
//! of the plain torso, its box holds it, and a loft with too few stations or stations out of order is
//! refused.

use bevy::math::Vec3;

use super::loft::Lofted;
use crate::life::body::Loft;

/// The stations of a horse-like trunk: place, half width, back line, belly line and widest line.
const ROWS: [[f32; 5]; 6] = [
    [-0.86, 0.50, 0.50, -0.55, 0.50],
    [-0.55, 0.82, 1.00, -1.00, 0.36],
    [-0.10, 0.92, 0.84, -0.94, 0.42],
    [0.30, 0.74, 0.86, -0.62, 0.55],
    [0.62, 0.84, 0.94, -0.72, 0.55],
    [0.88, 0.50, 0.66, -0.30, 0.55],
];

/// Half extents of the torso the loft is tested on, metres.
const HALF: Vec3 = Vec3::new(0.15, 0.2, 0.35);

/// Thinnest radius of the loft under test, metres.
const THIN: f32 = 0.005;

/// A short step, metres.
const STEP: f32 = 0.001;

/// Returns the loft under test.
fn lofted() -> Lofted {
    Lofted::of(&Loft::of(&ROWS), HALF, THIN).expect("six stations in order")
}

#[test]
fn a_loft_is_negative_inside_and_positive_outside_each_station() {
    let loft = lofted();
    for [along, wide, top, bottom, girth] in ROWS {
        let z = along * HALF.z;
        let (w, t, b) = (wide * HALF.x, top * HALF.y, bottom * HALF.y);
        let widest = b + girth * (t - b);
        assert!(loft.distance(Vec3::new(0.0, 0.5 * (t + b), z)) < 0.0);
        let skin = [
            (Vec3::new(0.0, t, z), Vec3::Y),
            (Vec3::new(0.0, b, z), Vec3::NEG_Y),
            (Vec3::new(w, widest, z), Vec3::X),
            (Vec3::new(-w, widest, z), Vec3::NEG_X),
        ];
        for (p, out) in skin {
            assert!(loft.distance(p).abs() < 1e-4, "station {along}: {p} off");
            assert!(loft.distance(p + out * STEP) > 0.0, "station {along}: {p}");
            assert!(loft.distance(p - out * STEP) < 0.0, "station {along}: {p}");
        }
    }
}

#[test]
fn a_loft_has_no_jump_between_stations_nor_across_its_caps() {
    let loft = lofted();
    let lines = [
        (0.0, 0.25),
        (0.0, -0.3),
        (0.1, 0.12),
        (0.2, -0.1),
        (0.05, -0.22),
    ];
    let steps = (2.6 * HALF.z / STEP) as usize;
    for (x, y) in lines {
        let at = |n: usize| loft.distance(Vec3::new(x, y, -1.3 * HALF.z + n as f32 * STEP));
        for n in 1..steps {
            let (before, here) = (at(n - 1), at(n));
            assert!(here.is_finite());
            assert!(
                (here - before).abs() < 3.0 * STEP,
                "line {x} {y}: {before} then {here} at step {n}"
            );
        }
    }
}

#[test]
fn a_loft_is_closed_by_a_cap_out_to_each_end_of_its_torso() {
    let loft = lofted();
    for (row, end) in [(ROWS[0], -1.0), (ROWS[5], 1.0)] {
        let widest = (row[3] + row[4] * (row[2] - row[3])) * HALF.y;
        let tip = Vec3::new(0.0, widest, end * HALF.z);
        let out = Vec3::Z * end;
        assert!(loft.distance(tip + out * STEP) > 0.0, "end {end} open");
        assert!(loft.distance(tip - out * STEP) < 0.0, "end {end} short");
        let far = loft.distance(tip + out * HALF.z);
        assert!((far - HALF.z).abs() < 0.1 * HALF.z, "end {end}: {far} m");
    }
}

#[test]
fn the_box_of_a_loft_holds_it() {
    let loft = lofted();
    let (low, high) = loft.bounds();
    let mut inside = 0;
    for n in 0..27_000 {
        let cell = Vec3::new((n % 30) as f32, (n / 30 % 30) as f32, (n / 900) as f32);
        let p = (cell / 14.5 - Vec3::ONE) * 1.3 * HALF;
        if loft.distance(p) < 0.0 {
            assert!(
                p.cmpge(low).all() && p.cmple(high).all(),
                "{p} out of its box"
            );
            inside += 1;
        }
    }
    assert!(inside > 2_000, "only {inside} points inside");
    assert!(loft.radius() > 0.5 * HALF.x && loft.radius() <= HALF.x);
}

#[test]
fn a_loft_of_one_station_or_out_of_order_is_refused() {
    assert!(Lofted::of(&Loft::of(&ROWS[..1]), HALF, THIN).is_none());
    let mut turned = ROWS;
    turned.swap(1, 4);
    assert!(Lofted::of(&Loft::of(&turned), HALF, THIN).is_none());
    assert!(Lofted::of(&Loft::of(&[ROWS[0]; 9]), HALF, THIN).is_none());
}
