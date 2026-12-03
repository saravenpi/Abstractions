//! Flecks that are not solid: a glowing spark, and a drop or a speck that nobody waits to hear land.
//! They are not drawn as balls of the pool but handed to the soft sheet as streaks stretched along
//! their flight: a spark glows and cools, a drop or a speck is lit, glossy when wet. A drop of blood,
//! tagged so its stain can be laid where it lands, stays a fleck.

use bevy::prelude::*;

use super::Fling;
use super::floor::Floor;
use super::rest::{Kind, kind};
use super::tune::{DROP_LIFE, SPARK_LIFE, WET};
use crate::effects::{Look, Puff};

/// Returns the ground of `fling`: the one its thrower names, else the terrain or the sea under it read
/// through `floor`, else a plane far under it.
fn ground(fling: &Fling, floor: Option<Floor>) -> (Vec3, Vec3) {
    let read = |floor: Floor| {
        let under = floor.under(fling.at, 0.0);
        (fling.at - under.normal * under.clear, under.normal)
    };
    fling
        .ground
        .or_else(|| floor.map(read))
        .unwrap_or((fling.at - Vec3::Y * 100.0, Vec3::Y))
}

/// Returns the soft streak `fling` is drawn as, or nothing for a chunk or a tagged drop, which stay
/// flecks. A spark starts at its colour brought under 1 and cools from there; a wet drop shines.
pub fn streak(fling: &Fling, floor: Option<Floor>) -> Option<Puff> {
    let (look, life) = match kind(fling) {
        Kind::Spark => (Look::Spark, SPARK_LIFE),
        Kind::Drop if fling.tag.is_none() => (
            Look::Drop(if fling.wet { 1.0 - WET } else { 0.0 }),
            DROP_LIFE,
        ),
        _ => return None,
    };
    let peak = fling.colour.into_iter().fold(1.0_f32, f32::max);
    Some(Puff {
        at: fling.at,
        velocity: fling.velocity,
        radius: fling.radius,
        grow: if look == Look::Spark {
            -0.5 * fling.radius / life
        } else {
            0.0
        },
        life,
        colour: fling.colour.map(|c| c / peak),
        alpha: 1.0,
        ground: ground(fling, floor),
        look,
    })
}
