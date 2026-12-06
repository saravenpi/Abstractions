//! Rounds and the robots of the other players: a round of this machine that passes near the puppet
//! of another robot strikes it, and the session tells that player.

use bevy::prelude::*;

use super::BulletTracer;
use super::ballistics::{TraceHits, bullet_energy};
use super::range::carried;
use super::state::RobotStruck;
use crate::combat;
use crate::craft::matter::bullet_mass;

/// Radius around a remote robot centre matched by bullet segments, in metres.
const PUPPET_RADIUS: f32 = 0.7;

/// Returns the closest point along segment `seg` within [`PUPPET_RADIUS`] of `centre`.
pub(super) fn puppet_reach(seg: [Vec3; 2], centre: Vec3) -> Option<Vec3> {
    let span = seg[1] - seg[0];
    let share = (centre - seg[0]).dot(span) / span.length_squared().max(f32::EPSILON);
    let nearest = seg[0] + span * share.clamp(0.0, 1.0);
    (nearest.distance(centre) < PUPPET_RADIUS).then_some(nearest)
}

/// Checks segment `seg` against remote player puppets, writes the blow on the one struck and returns
/// where it struck. A round flies among them only on a planet the anchor places.
pub fn pvp_hit(
    tracer: &BulletTracer,
    seg: [Vec3; 2],
    placed: bool,
    hits: &mut TraceHits,
) -> Option<Vec3> {
    let remotes = hits.remotes.as_deref().filter(|_| placed)?;
    let struck = remotes.robots.iter().find_map(|(victim, track)| {
        let body = hits.puppets.get(track.puppet?).ok()?.translation();
        let at = puppet_reach(seg, body)?;
        Some(RobotStruck {
            victim: *victim,
            body,
            at,
            dir: tracer.vel.normalize_or(Vec3::NEG_Z),
            joules: bullet_energy(tracer.damage, tracer.ammo) * carried(tracer, at),
            cut: true,
            momentum: bullet_mass(tracer.ammo) * tracer.vel.length(),
            kind: combat::Blow::Shot,
        })
    })?;
    hits.robots.write(struck);
    Some(struck.at)
}
