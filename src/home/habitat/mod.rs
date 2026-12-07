//! The habitat: the house of the robot. One level, three rooms behind real walls: the workshop bay where
//! it crafts, the hall where it lives, with its console under the window to the pad, its galley, its table
//! and its grow rack, and the repair bay where it wakes on the pad of the repair station and rests in the
//! corner. Pipes, cables and guide lines on the floor run through all three. It stands level on a
//! foundation that reaches the ground, with a porch and a ramp up to its sliding door.

mod galley;
mod hall;
mod nook;
mod porch;
mod repair;
mod roof;
mod services;
mod shell;
mod skin;
mod wall;
mod workshop;

pub use repair::BERTHS;
#[cfg(test)]
pub use repair::{CIRCLE, CRADLE};

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::draft::Draft;
use super::fixture::Fitting;
use super::lot::Lot;
use super::paint::Paint;
use super::tune::HABITAT;

/// Outer length, inner height from the floor to the ceiling, and outer depth of the habitat in metres.
pub const SIZE: Vec3 = Vec3::new(14.0, 2.8, 9.0);

/// Thickness in metres of an outer wall, of a wall between two rooms, of the floor and of the roof.
pub const THICK: (f32, f32, f32, f32) = (0.25, 0.2, 0.3, 0.25);

/// Height in metres of the floor above the highest ground under the habitat.
pub const CLEAR: f32 = 0.4;

/// Centre of the doorway, in the middle of the front wall. The floor is at height zero.
pub const DOOR: Vec3 = Vec3::new(1.5, 1.1, 4.375);

/// Clear width and height of the doorway in metres.
pub const DOORWAY: Vec2 = Vec2::new(1.2, 2.2);

/// Where the home marker stands: above the middle of the roof, so that its icon sits on the house.
pub const HOME: Vec3 = Vec3::new(0.0, SIZE.y + THICK.3 + 1.5, 0.0);

/// Where the walls between the rooms stand, right of the centre: the workshop bay is left of the
/// first, the repair bay right of the second, and the hall between them.
pub const ROOMS: (f32, f32) = (-2.4, 3.4);

/// Where the cables of the yard plug into the habitat: on the back wall for the solar panels, on the
/// west wall for the mast.
pub const SOCKETS: [Vec3; 2] = [Vec3::new(-4.0, 0.5, -4.95), Vec3::new(-7.4, 0.5, 2.0)];

/// Where the ground is read under the habitat, right and back of its centre: a grid under the floor
/// and two points under the porch.
pub const FEET: [Vec2; 17] = [
    Vec2::new(-7.0, -4.5),
    Vec2::new(-3.5, -4.5),
    Vec2::new(0.0, -4.5),
    Vec2::new(3.5, -4.5),
    Vec2::new(7.0, -4.5),
    Vec2::new(-7.0, 0.0),
    Vec2::new(-3.5, 0.0),
    Vec2::new(0.0, 0.0),
    Vec2::new(3.5, 0.0),
    Vec2::new(7.0, 0.0),
    Vec2::new(-7.0, 4.5),
    Vec2::new(-3.5, 4.5),
    Vec2::new(0.0, 4.5),
    Vec2::new(3.5, 4.5),
    Vec2::new(7.0, 4.5),
    Vec2::new(0.4, 6.1),
    Vec2::new(2.6, 6.1),
];

/// A box of furniture: its two corners in the frame of the habitat, and its colour.
pub type Piece = ([f32; 3], [f32; 3], Paint);

/// Adds the boxes `pieces` to the furniture of the rooms.
pub fn furnish(draft: &mut Draft, pieces: &[Piece]) {
    draft.furnish(|soup| {
        for (lo, hi, rgb) in pieces {
            soup.slab(Vec3::from(*lo), Vec3::from(*hi), *rgb);
        }
    });
}

/// Returns the pose of the habitat on `lot`, in the frame of the base.
pub fn pose(lot: &Lot) -> Affine3A {
    lot.stand(HABITAT, &FEET, CLEAR)
}

/// Returns the fixtures drawn in the furniture, in the frame of the habitat: the workbench and the
/// repair station.
pub fn fittings() -> [Fitting; 2] {
    [workshop::fitting(), repair::fitting()]
}

/// Draws the habitat at its spot: the shell, the porch, the roof, the three rooms and what runs through
/// them.
pub fn build(draft: &mut Draft) {
    draft.stand(HABITAT, &FEET, CLEAR);
    shell::build(draft);
    skin::build(draft);
    porch::build(draft);
    roof::build(draft);
    workshop::build(draft);
    hall::build(draft);
    galley::build(draft);
    repair::build(draft);
    nook::build(draft);
    services::build(draft);
}
