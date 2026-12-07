//! The hull as it is drawn: the outline of `frame`, open over the cockpit so that the tub, the
//! seat and the pilot inside are seen from outside and from the seat.

use bevy::prelude::*;

use super::frame::{FUSELAGE, JOINT, POST, PRE, SIDES, SPINE, rim};
use super::plating::{cone, plating};
use crate::ship::solid::Solid;

/// Where the mouth of the cockpit starts and ends along z: it is open over both seats, and ends
/// at the back of the passenger seat. The joint between the nose and the body lies between the
/// two.
pub const MOUTH: (f32, f32) = (-2.2, 0.15);

/// Half width of the mouth at its front, at the joint and at its back. It stays inside the
/// foot of the canopy, so the glass covers all of it.
pub const HALF: [f32; 3] = [0.33, 0.38, 0.38];

/// Returns the station of the fuselage at `z`, between the two stations around it.
pub fn station(z: f32) -> [f32; 4] {
    let after = FUSELAGE.iter().position(|s| s[0] >= z).unwrap_or(1).max(1);
    let (a, b) = (FUSELAGE[after - 1], FUSELAGE[after]);
    let t = (z - a[0]) / (b[0] - a[0]);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Returns the three stations of the mouth: its front, the joint and its back.
pub fn mouth() -> [[f32; 4]; 3] {
    [station(MOUTH.0), FUSELAGE[JOINT], station(MOUTH.1)]
}

/// Returns the point of the roof of the hull at `station` that is `half` metres to the right
/// of the middle, or to the left for a negative `half`: the lip of the mouth.
pub fn lip(station: [f32; 4], half: f32) -> Vec3 {
    let (top, shoulder, chine) = (rim(station, 4), rim(station, 3), rim(station, 2));
    let ax = half.abs();
    let at = if ax <= shoulder.x {
        top.lerp(shoulder, ax / shoulder.x)
    } else {
        shoulder.lerp(chine, (ax - shoulder.x) / (chine.x - shoulder.x))
    };
    Vec3::new(at.x * half.signum(), at.y, at.z)
}

/// Adds one panel of a fuselage band with `step` corners per step, leaving the roof open over the
/// cockpit when `halves` is given.
fn panel(
    solid: &mut Solid,
    (a, b): ([f32; 4], [f32; 4]),
    halves: Option<(f32, f32)>,
    (i, step): (u32, u32),
) {
    let next = i + step;
    let out = rim([0.0, 1.0, 1.0, 0.0], i) + rim([0.0, 1.0, 1.0, 0.0], next);
    let (from, to) = (rim(a, i), rim(b, i));
    if let Some((wa, wb)) = halves {
        if i == 2 {
            solid.quad([from, lip(a, wa), lip(b, wb), to], out);
        } else if next == 6 {
            solid.quad([lip(a, -wa), rim(a, 6), rim(b, 6), lip(b, -wb)], out);
        } else if !(2..6).contains(&i) {
            solid.quad([from, rim(a, next), rim(b, next), to], out);
        }
    } else {
        solid.quad([from, rim(a, next), rim(b, next), to], out);
    }
}

/// Adds the skin of the fuselage between the stations `a` and `b`, the panel `i` in the tone
/// `tones[i]`. With `halves` the roof faces are left open between the lips, which are that
/// far from the middle at `a` and at `b`.
fn band(
    solid: &mut Solid,
    pair: ([f32; 4], [f32; 4]),
    halves: Option<(f32, f32)>,
    tones: [u8; 16],
    step: u32,
) {
    for i in (0..SIDES).step_by(step as usize) {
        solid.set_tone(tones[i as usize]);
        panel(solid, pair, halves, (i, step));
    }
}

/// Adds the fan that closes the fuselage from `end` to `station`, facing `out`, in the tones
/// of `tones`.
fn cap(solid: &mut Solid, end: Vec3, (station, out): ([f32; 4], Vec3), tones: [u8; 16], step: u32) {
    for i in (0..SIDES).step_by(step as usize) {
        solid.set_tone(tones[i as usize]);
        solid.tri([end, rim(station, i), rim(station, i + step)], out);
    }
}

/// Returns the two halves of the fuselage at corner stride `step` (1 for near, 2 for far).
pub(super) fn hull_with(step: u32) -> [Solid; 2] {
    let (mut body, mut nose) = (Solid::default(), Solid::default());
    let [front, joint, back] = mouth();
    let (first, last) = (FUSELAGE[0], FUSELAGE[FUSELAGE.len() - 1]);
    cap(&mut nose, SPINE[0], (first, Vec3::NEG_Z), cone(0), step);
    for (k, pair) in FUSELAGE[..=PRE].windows(2).enumerate() {
        band(&mut nose, (pair[0], pair[1]), None, cone(k), step);
    }
    band(&mut nose, (FUSELAGE[PRE], front), None, plating(), step);
    band(
        &mut nose,
        (front, joint),
        Some((HALF[0], HALF[1])),
        plating(),
        step,
    );
    band(
        &mut body,
        (joint, back),
        Some((HALF[1], HALF[2])),
        plating(),
        step,
    );
    band(&mut body, (back, FUSELAGE[POST]), None, plating(), step);
    for pair in FUSELAGE[POST..].windows(2) {
        band(&mut body, (pair[0], pair[1]), None, plating(), step);
    }
    cap(&mut body, SPINE[2], (last, Vec3::Z), plating(), step);
    [body, nose]
}

/// Returns the two halves of the fuselage as they are drawn, the body and the nose, with the
/// mouth of the cockpit open in their roof and nothing across the joint between them. Every
/// station is a ring of the same corners, so all the panels share their edges.
pub fn hull() -> [Solid; 2] {
    hull_with(1)
}
