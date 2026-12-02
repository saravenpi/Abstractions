//! Footfalls of heavy animals: every foot that lands under an animal of [`FOOTFALL_KG`] or more is told
//! once, where it landed and how heavy the animal is, for the sounds of its steps and the dust they
//! raise. The only part of the motion that touches the ECS. Each client tells the footfalls of the
//! animals it draws, followers included, so nothing about a step goes on the wire.

use bevy::prelude::*;

use super::tune::FOOTFALL_KG;
use crate::fauna::beast::Beast;
use crate::fauna::{Frozen, Posed, gate};
use crate::screens::playing;
use crate::space::Anchor;
use crate::world::Terrain;

/// A foot of a heavy animal landed this frame.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Footfall {
    /// Where the foot landed, in render space.
    pub at: Vec3,
    /// Mass of the whole animal in kilograms.
    pub weight_kg: f32,
    /// Index of the leg whose foot landed, in the order of the body's legs.
    pub foot: u8,
}

/// Registers the footfalls: told after the walk stepped every drawn animal.
pub fn plugin(app: &mut App) {
    app.add_message::<Footfall>().add_systems(
        Update,
        tell.after(Posed)
            .run_if(playing)
            .run_if(gate::living)
            .run_if(any_with_component::<Beast>),
    );
}

/// Tells every foot that landed in the last step of a drawn animal of [`FOOTFALL_KG`] or more, and
/// clears the feet told, so an animal the walk skipped is not told again.
fn tell(
    anchor: Res<Anchor>,
    terrain: Res<Terrain>,
    mut beasts: Query<&mut Beast, Without<Frozen>>,
    mut out: MessageWriter<Footfall>,
) {
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for mut beast in &mut beasts {
        if beast.motion.falls == 0 {
            continue;
        }
        let falls = std::mem::take(&mut beast.motion.falls);
        let kg = life
            .species
            .get(usize::from(beast.index))
            .map_or(0.0, |s| s.history.mass);
        if kg < FOOTFALL_KG {
            continue;
        }
        let landed = beast.motion.feet.iter().enumerate().take(64);
        for (i, foot) in landed.filter(|(i, _)| falls & (1u64 << i) != 0) {
            out.write(Footfall {
                at: anchor.to_render(beast.spot.planet(foot.at)),
                weight_kg: kg,
                foot: i as u8,
            });
        }
    }
}
