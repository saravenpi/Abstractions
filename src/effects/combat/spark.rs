//! The sparks of a blow: not drawn on the canvas but thrown as glowing streaks of the soft sheet, out
//! of the struck surface in a wide cone, cooling and falling under gravity, so every spark of the game
//! is one family, stretched along its flight
//! (<https://docs.unity.com/en-us/engine/current/script-reference/unityengine/particlesystemrenderer/lengthscale>).

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::look::{Form, Plan, Spec};
use super::tune::{SPREAD, STREAK_REACH, STREAK_WIDTH};
use crate::condition::luck;
use crate::effects::{Look, Puff};

/// Share of the life of its burst a spark takes to fly out its reach, at first speed.
const QUICK: f32 = 0.3;

/// Returns spark `i` of the burst `spec` at `at`, thrown out along `axis` and rolled by `seed`, falling
/// toward a ground `up`: a streak as wide as the canvas streak was, as fast as it flew its reach, in
/// the colour of the blow brought under 1 and dimmed as the blow was.
pub fn spark(spec: &Spec, (at, axis, up): (Vec3, Vec3, Vec3), seed: u32, i: u32) -> Puff {
    let roll = |salt: u32| luck(seed ^ i.wrapping_mul(0x9e37) ^ salt);
    let (u, v) = axis.any_orthonormal_pair();
    let turn = roll(0x51) * TAU;
    let lean = (u * turn.cos() + v * turn.sin()) * SPREAD * roll(0xa3);
    let way = (axis + lean).normalize_or(axis);
    let reach = spec.size * (STREAK_REACH + 0.6 * roll(0x7f));
    let peak = spec.colour.max_element().max(1e-3);
    Puff {
        at,
        velocity: way * reach / (QUICK * spec.life.max(1e-3)),
        radius: 0.5 * spec.size * STREAK_WIDTH,
        grow: 0.0,
        life: spec.life,
        colour: (spec.colour / peak.max(1.0)).to_array(),
        alpha: peak.min(1.0),
        ground: (at - up * spec.size, up),
        look: Look::Spark,
    }
}

/// Throws the sparks of `plan` at `at` along `axis` over a ground `up` to `out`, rolled by `seed`, and
/// returns the plan without them, for the canvas.
pub fn shed(
    plan: Plan,
    (at, axis, up): (Vec3, Vec3, Vec3),
    seed: u32,
    out: &mut impl FnMut(Puff),
) -> Plan {
    plan.map(|spec| {
        let spec = spec?;
        let Form::Streaks(count) = spec.form else {
            return Some(spec);
        };
        (0..u32::from(count)).for_each(|i| out(spark(&spec, (at, axis, up), seed, i)));
        None
    })
}
