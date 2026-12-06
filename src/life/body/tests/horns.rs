//! Tests of horns: every horn on a head roots above the mouth line, no horn passes through the mouth
//! or the lower jaw, and only the nasal horn of a rhino grows on the snout or leans to the front.

use std::f32::consts::FRAC_PI_6;

use bevy::math::Vec3;

use super::every;
use crate::life::Guild;
use crate::life::body::fine::skull::Skull;
use crate::life::body::head::Kin;
use crate::life::body::{Part, PartKind, ShapeKind};

/// Points tested along each horn, its socket and its tip included.
const SAMPLES: u16 = 16;

/// Returns true when `p`, in the frame of the head of `skull`, lies in its mouth or its lower jaw:
/// from the chin up to the top of the lower jaw, within the width of the head, from half a head in
/// front of the nose back to the angle of the jaw.
fn mouth(skull: &Skull, p: Vec3) -> bool {
    let t = 0.5 * (p.z / skull.half.z + 1.0);
    if !(-0.5..=skull.span().1).contains(&t) {
        return false;
    }
    let (face, u) = (skull.face, t.max(0.0));
    let (low, high) = (face.chin(u), skull.bite(u)[1]);
    (low * skull.half.y..=high * skull.half.y).contains(&p.y)
        && p.x.abs() <= face.wide(u) * skull.half.x
}

/// Checks the horn `horn` on the head `head` of a species that eats as `guild`, named `name`.
fn check(head: &Part, horn: &Part, guild: Guild, name: &str) {
    let skull = Skull::of(head, guild);
    let dir = (horn.rest * Vec3::NEG_Y).normalize();
    let t = 0.5 * (horn.socket.z / skull.half.z + 1.0);
    let kin = Kin::ALL[(head.taper as usize).min(Kin::ALL.len() - 1)];
    match t < skull.face.muzzle {
        true => assert!(
            kin == Kin::Rhino && horn.side == 0,
            "{name}: a horn on the snout of a {kin:?}, side {}",
            horn.side
        ),
        false => assert!(
            dir.angle_between(Vec3::NEG_Z) >= FRAC_PI_6,
            "{name}: points {dir:?}, toward the front"
        ),
    }
    for k in 0..=SAMPLES {
        let p = horn.socket + dir * horn.size.y * f32::from(k) / f32::from(SAMPLES);
        assert!(!mouth(&skull, p), "{name}: passes the mouth at {p:?}");
    }
}

#[test]
fn horns_root_on_the_cranium_and_clear_the_mouth() {
    let mut horns = 0;
    every(|body, form, role| {
        for (index, part) in body.parts.iter().enumerate() {
            let host = part.parent.map(|p| body.parts[usize::from(p)]);
            let Some(head) = host.filter(|h| h.kind == PartKind::Head) else {
                continue;
            };
            if (part.kind, part.shape) == (PartKind::Horn, ShapeKind::Spike) {
                horns += 1;
                let name = format!("{form:?} {:?} horn {index}", role.guild);
                check(&head, part, role.guild, &name);
            }
        }
    });
    assert!(horns > 50, "only {horns} horns tested");
}
