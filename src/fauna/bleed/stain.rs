//! Stains: a drop of blood that lands leaves a mark on the ground, in the colour of the blood of the
//! species that bled.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::tune::{FLOOR, TRAIL};
use crate::effects::Landed;
use crate::fauna::place::{Spot, east};
use crate::fauna::senses::{Blood as Marks, Drip};
use crate::life::blood::{drop_volume, stain};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Clock};
use crate::world::Terrain;

/// Returns the drop that a fleck of `radius` metres leaves where it landed at unit direction `at`
/// flying along `heading` in planet axes, species `species`, at universe time `time`: a stain as wide
/// as the film the drop spreads into, kept within [`TRAIL`].
pub fn drip(at: DVec3, heading: DVec3, (species, radius): (u16, f32), time: f64) -> Drip {
    let flat = heading - at * heading.dot(at);
    let facing = if flat.length_squared() > 1e-12 {
        flat.normalize()
    } else {
        east(at)
    };
    Drip {
        at,
        facing,
        species,
        size: stain(drop_volume(radius)).clamp(TRAIL[0], TRAIL[1]),
        time,
        floor: None,
    }
}

/// Lays a mark of every drop of blood that landed, unless the blood is turned off.
pub fn lay(
    mut landed: MessageReader<Landed>,
    (anchor, terrain, clock): (Res<Anchor>, Res<Terrain>, Res<Clock>),
    settings: Res<Persistent<Settings>>,
    mut marks: ResMut<Marks>,
) {
    if !settings.gameplay.blood {
        landed.clear();
        return;
    }
    let radius = terrain.globe().radius();
    for drop in landed.read() {
        let Some(species) = drop.tag else { continue };
        let pos = anchor.to_frame(drop.at);
        let heading = anchor.rotation.inverse() * drop.heading.as_dvec3();
        let mark = drip(
            pos.normalize(),
            heading,
            (species, drop.radius),
            clock.seconds,
        );
        let mark = Drip {
            floor: floor(&terrain, pos),
            ..mark
        };
        marks.bleed(mark, None, radius);
    }
}

/// Returns the distance from the planet centre of the floor that planet position `pos` lies on, when
/// it lies more than [`FLOOR`] metres over the drawn ground of `terrain`, as the floor of the habitat
/// does; nothing on the ground itself.
fn floor(terrain: &Terrain, pos: DVec3) -> Option<f64> {
    let radius = terrain.globe().radius();
    let ground = Spot::at(pos, radius).ground(terrain, Vec2::ZERO);
    let over = pos.length() - radius - f64::from(ground);
    (over > f64::from(FLOOR)).then_some(pos.length())
}
