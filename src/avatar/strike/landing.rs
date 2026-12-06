//! Landing: what a thrown spear carries when it arrives, as a blow on an animal and as an impact on
//! the ground.

use bevy::prelude::*;

use super::flight::{Rest, Spear};
use super::hit::{Hit, Tip};
use super::javelin::Soil;
use super::javelin::tune::ROCK;
use super::outcome::Outcome;
use super::tune::GROUND;
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::{Intent, blow};

/// Returns the hit `spear` lands now on `part` of `victim` at `at`, carrying its kinetic energy
/// ½mv², dull when its point is worn out.
pub fn arrival(spear: &Spear, (victim, part, at): (Entity, Entity, Vec3)) -> Hit {
    let speed = spear.velocity.length();
    let mut landed = blow(&spear.item.build, Intent::Throw, &spear.item.place);
    landed.energy = 0.5 * spear.item.throw.mass * speed * speed;
    landed.dull = spear.item.dull;
    Hit {
        attacker: spear.body,
        item: spear.item.id,
        victim,
        part,
        at,
        along: spear.velocity / speed.max(f32::EPSILON),
        blow: landed,
        intent: Intent::Throw,
        tip: Tip {
            stiffness: spear.item.build.head.material.stiffness,
            mass: spear.item.build.head.mass,
        },
        outcome: Outcome::Clean,
        load: crate::craft::gun::Load::Plain,
    }
}

/// Counts the blow `spear` just landed on the tool it carries out of the pack, whose joints the
/// pack cannot reach while it is out, and dulls its point once that has taken the blows of its life.
pub fn spent(spear: &mut Spear) {
    let place = spear.item.place;
    if let Some((item, _)) = spear.lent.as_mut() {
        item.recipe.wear.hit();
        spear.item.dull = item.dull(&place);
    }
}

/// Returns true when `spear` is in the air and its point is at `now`, no further from where it was
/// last swept than its shaft and a frame of flight could take it: the hand that let it go on its
/// first frame, a rebase of the world in between is not a path through it.
pub fn steady(spear: &Spear, now: Vec3) -> bool {
    let most = spear.velocity.length() * 0.2 + 1.0 + spear.item.build.reach();
    spear.rest == Rest::Flying && now.distance(spear.was) <= most
}

/// Returns the impact of `spear` arriving at `point` on ground of `soil`: its energy on soil, which
/// gives way far more than any animal and thuds, or on rock, which clacks.
pub fn grounded(spear: &Spear, point: Vec3, soil: Soil) -> Impact {
    let (stiffness, mass) = match soil {
        Soil::Soft(_) => GROUND,
        Soil::Hard => ROCK,
    };
    let speed = spear.velocity.length();
    let head = &spear.item.build.head;
    Impact {
        at: point,
        joules: 0.5 * spear.item.throw.mass * speed * speed,
        cut: false,
        outer: Outer::Ground,
        struck: Body { stiffness, mass },
        tool: Body {
            stiffness: head.material.stiffness,
            mass: head.mass,
        },
        deflected: false,
    }
}
