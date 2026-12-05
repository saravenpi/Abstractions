//! Tests that what grows on a back grows out of it: no horn stands on a torso unless it is a row of the
//! ridge, a back carries one dorsal feature at most, and the base of a sail lies on the back line of the
//! trunk along its whole length, neither in the air over a dip nor lost deep under the withers.

use bevy::math::Vec3;

use super::every;
use crate::life::body::feature::back::line;
use crate::life::body::{Body, Part, PartKind, ridge, sail};

/// Most height a point of the base of a sail may stand over the back line, in half heights of the
/// torso: the back line is read straight between the stations of the loft, which the hide joins by a
/// curve.
const AIR: f32 = 0.04;

/// Most depth a point of the base of a sail may lie under the back line, in half heights of the torso:
/// how far a back dips or rises along the sail, and how deep the sail is seated.
const DEEP: f32 = 0.45;

/// Places along the base of a sail at which it is read.
const PLACES: usize = 12;

/// Returns the kind of the part that part `part` of `body` grows from.
fn host(body: &Body, part: &Part) -> Option<PartKind> {
    part.parent.map(|p| body.parts[usize::from(p)].kind)
}

/// A horn on a torso is a row of the ridge: no lone spike stands on a chest or a shoulder.
#[test]
fn no_horn_stands_on_a_torso_but_a_row_of_the_ridge() {
    let mut rows = 0;
    every(|body, form, _| {
        for (i, part) in body.parts.iter().enumerate() {
            let on = part.kind == PartKind::Horn && host(body, part) == Some(PartKind::Torso);
            assert!(
                !on || ridge::is(part),
                "{form:?} part {i}: a lone {:?} on the torso",
                part.shape
            );
            rows += usize::from(on);
        }
    });
    assert!(rows > 200, "only {rows} rows on a torso");
}

/// A back carries a sail or one row of spines or plates, never two dorsal features.
#[test]
fn a_back_carries_one_dorsal_feature() {
    every(|body, form, _| {
        let on = |p: &&Part| host(body, p) == Some(PartKind::Torso);
        let sails = body.parts.iter().filter(on).filter(|p| sail::is(p)).count();
        let rows = body
            .parts
            .iter()
            .filter(on)
            .filter(|p| ridge::is(p))
            .count();
        assert!(sails <= 1, "{form:?}: {sails} sails on the back");
        assert!(rows <= 1, "{form:?}: {rows} rows on the back");
        assert!(sails == 0 || rows == 0, "{form:?}: a sail and a row");
    });
}

/// Returns how far under the back line of the torso of `body` the base of its sail `part` lies at the
/// share `u` of that base, in half heights of the torso: negative in the air.
fn under(body: &Body, part: &Part, u: f32) -> f32 {
    let half = 0.5 * body.parts[0].size;
    let p = part.socket + part.rest * Vec3::new(0.0, 0.0, (u - 0.5) * part.size.z);
    line(body, p.z / half.z.max(1e-4)) - p.y / half.y.max(1e-4)
}

/// The base of a dorsal sail follows the back line of its trunk along its whole length.
#[test]
fn the_base_of_a_sail_lies_on_the_back_line() {
    let mut sails = 0;
    every(|body, form, _| {
        let dorsal = |p: &&Part| sail::is(p) && p.parent == Some(0);
        for part in body.parts.iter().filter(dorsal) {
            for k in 0..=PLACES {
                let deep = under(body, part, k as f32 / PLACES as f32);
                assert!(
                    (-AIR..=DEEP).contains(&deep),
                    "{form:?}: a sail {deep} half heights under the back at place {k}"
                );
            }
            sails += 1;
        }
    });
    assert!(sails > 100, "only {sails} sails");
}
