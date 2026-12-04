//! Where an animal heads this frame and at what pace: its place in its herd, its den when wounded, or
//! a place on the floor of its cave; full detail near a robot, kept out of the sea on a world with
//! one.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Ctx;
use crate::fauna::beast::Beast;
use crate::fauna::lead::goal;
use crate::fauna::motion::Detail;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::fauna::steer::{Aim, Pace};
use crate::fauna::tune::{NEAR, NEAR_SLACK, STAND_OFF, STRIKE_SHARE};
use crate::fauna::{Kind, attack};
use crate::life::{Species, herd::Herd};

/// Returns whether an animal `length` metres long, `metres` from the nearest robot, is near enough for
/// full detail: within [`NEAR`] past its length, or [`NEAR_SLACK`] further when it was `kept` in full
/// detail, so that one at the edge does not switch every frame.
pub fn close(metres: f64, length: f32, kept: bool) -> bool {
    let edge = NEAR + length + NEAR_SLACK * f32::from(u8::from(kept));
    metres < f64::from(edge)
}

/// Returns where `beast` of `species` should go this frame, in its frame: a place on the floor of its
/// cave when it lives in one, else its den when it has one, else its place in its herd.
pub(super) fn aim(ctx: &Ctx, beast: &Beast, species: &Species) -> Aim {
    if let Some(cave) = beast.cave {
        return cave.roam(beast.lead.key(), ctx.time);
    }
    let radius = ctx.solid.terrain().globe().radius();
    if let Some(den) = beast.wits.den {
        return Aim {
            place: beast.spot.local(den * radius),
            flow: Vec3::ZERO,
            excite: 0.5,
        };
    }
    let own = beast.lead.key().0;
    let find = |h: &&(u64, Option<Herd>)| h.0 == own;
    let herd = ctx
        .scratch
        .herds
        .iter()
        .find(find)
        .and_then(|h| h.1.as_ref());
    let still = Aim {
        place: beast.motion.root.at,
        flow: Vec3::ZERO,
        excite: 0.0,
    };
    let goal = goal(&beast.lead, herd, (ctx.hunts, species), ctx.time, radius);
    goal.map_or(still, |g| Aim {
        place: beast.spot.local(g.dir * radius),
        flow: (beast.spot.rot.inverse() * g.flow).as_vec3(),
        excite: g.excite,
    })
}

/// Returns the pace of `beast` of `species`: full detail near the nearest robot. A body in a cave
/// knows no sea: its floor may lie under the level of the sea outside.
pub(super) fn pace(ctx: &Ctx, beast: &Beast, species: &Species) -> Pace {
    let here = beast.spot.planet(beast.motion.root.at);
    let dist = |a: &DVec3, b: &DVec3| {
        a.distance_squared(here)
            .total_cmp(&b.distance_squared(here))
    };
    let nearest = ctx.robots.iter().copied().min_by(dist).unwrap_or(here);
    let kept = beast.motion.detail == Some(Detail::Full);
    let near = close(here.distance(nearest), species.body.length, kept);
    let globe = ctx.solid.terrain().globe();
    let level = globe.radius() + f64::from(globe.sea_level());
    let rise = beast.spot.rise(beast.motion.root.at.xz(), level);
    let wet = globe.has_sea() && beast.cave.is_none();
    let body = &species.body;
    Pace {
        gravity: globe.gravity() as f32,
        top: attack::top(species, globe.gravity() as f32)
            * beast.wits.health.pace()
            * beast.wits.broken.pace(body),
        detail: if near { Detail::Full } else { Detail::Cheap },
        strike: strike(beast, species),
        sea: [f32::NEG_INFINITY, rise][usize::from(wet)],
        robot: (beast.spot.local(nearest), species.history.mass < ROBOT_KG),
    }
}

/// Returns the metres from its root within which `beast` of `species` strikes what it goes for:
/// [`STRIKE_SHARE`] of the reach of its longest attack that neither runs nor sweeps behind, or
/// [`STAND_OFF`] past its length when it has none.
fn strike(beast: &Beast, species: &Species) -> f32 {
    let near = [Kind::Trample, Kind::Swipe, Kind::Lunge, Kind::Bite];
    let reach = near
        .into_iter()
        .filter(|k| k.can(species, beast.wits.broken))
        .map(|k| k.reach(&attack::Drawn::of(beast, species)))
        .fold(0.0, f32::max);
    if reach > 0.0 {
        STRIKE_SHARE * reach
    } else {
        STAND_OFF + species.body.length
    }
}
