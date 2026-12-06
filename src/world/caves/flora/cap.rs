//! The cap of a fungus: its profile turned round the axis of the fungus, every ring pushed off a true
//! circle by its wobble, from the stem out under the cap, round the rolled rim and in over the crown;
//! and the gill plates under it, long ones from the stem and short ones from halfway out.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::lathe::{Axis, Part};
use super::profile::{Profile, Wobble};
use super::shroom::Shroom;
use super::skin::{Knot, Paint, Row, Skin};
use super::tune::{GILL_DEPTH, GILL_ROWS, GILLS, SIDES};

/// One cap being laid: the frame at the top of its stem, its radius, its profile and its wobble.
struct Laying {
    /// The frame at the top of the stem.
    axis: Axis,
    /// The radius of the cap, in metres.
    radius: f32,
    /// Its profile by its age.
    profile: Profile,
    /// How its rim strays from a circle.
    wobble: Wobble,
}

impl Laying {
    /// Returns the point at the turn `share` of the profile point `p`, in shares of the radius.
    fn at(&self, share: f32, p: Vec2) -> Vec3 {
        let out = p.x * self.wobble.out(share);
        let up = p.y + self.wobble.lift(share, p.x);
        self.axis.at(share, out * self.radius, up * self.radius)
    }

    /// Returns the ring of the profile point `p`, `along` metres down the profile, painted `paint`.
    fn ring(&self, p: Vec2, along: f32, paint: Paint) -> Row {
        let knots = (0..=SIDES.0).map(|s| {
            let share = s as f32 / SIDES.0 as f32;
            let uv = Vec2::new(share, along);
            Knot {
                at: self.at(share, p),
                uv,
                swing: 0.0,
            }
        });
        Row {
            knots: knots.collect(),
            paint,
        }
    }
}

/// Adds the gill plates of the cap `laying` to `skin` in colour `tone`.
fn gills(skin: &mut Skin, laying: &Laying, tone: [f32; 3]) {
    let paint = Paint {
        tone,
        part: Part::Gill,
        phase: 0.0,
    };
    for g in 0..GILLS {
        let share = (g as f32 + 0.5) / GILLS as f32;
        let from = if g % 2 == 0 { 0.08 } else { 0.45 };
        let rows: Vec<Row> = (0..=GILL_ROWS)
            .map(|j| {
                let t = from + (0.97 - from) * j as f32 / GILL_ROWS as f32;
                let top = laying.profile.under(t);
                let depth = GILL_DEPTH * (0.15 + 0.85 * (PI * (0.2 + 0.8 * t)).sin().max(0.0));
                let at = |p: Vec2| Knot {
                    at: laying.at(share, p),
                    uv: Vec2::new(share, t * laying.radius),
                    swing: 0.0,
                };
                let knots = vec![at(top), at(top - Vec2::Y * depth)];
                Row { knots, paint }
            })
            .collect();
        skin.sheet(&rows, false);
    }
}

/// Adds the cap of `shroom` to `skin` in colour `col`: its rolled skin over the crown, the underside in
/// the shade, `under` its colour, and the gills there.
pub fn cap(skin: &mut Skin, shroom: &Shroom, (col, under): ([f32; 3], [f32; 3])) {
    let laying = Laying {
        axis: Axis::along(shroom.top, shroom.axis, Vec3::X),
        radius: shroom.cap,
        profile: Profile::of(shroom.age),
        wobble: Wobble::of(shroom.seed),
    };
    let paint = |part: Part| Paint {
        tone: if part == Part::Cap { col } else { under },
        part,
        phase: 0.0,
    };
    let line = laying.profile.line();
    let mut along = 0.0;
    let mut rows = Vec::with_capacity(line.len());
    for (k, (p, part)) in line.iter().enumerate() {
        along += k.checked_sub(1).map_or(0.0, |j| line[j].0.distance(*p)) * shroom.cap;
        rows.push(laying.ring(*p, along, paint(*part)));
    }
    skin.sheet(&rows, true);
    let crown = Vec2::new(0.0, laying.profile.dome);
    let hub = Knot {
        at: laying.at(0.0, crown),
        uv: Vec2::new(
            0.5,
            along + line.last().map_or(0.0, |(p, _)| p.distance(crown)) * shroom.cap,
        ),
        swing: 0.0,
    };
    skin.fan(SIDES.0 + 1, hub, paint(Part::Cap));
    gills(skin, &laying, under.map(|c| c * 0.85));
}
