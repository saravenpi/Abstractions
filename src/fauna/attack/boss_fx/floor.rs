//! The floor under a glob or a ring of dust: an animal that lives in a cave spits and stomps in its
//! chamber, so what it throws lands on the floor of that chamber, not on the hill over it. The thrower is
//! the animal whose frame the glob or the ring flies in.

use bevy::prelude::*;

use crate::fauna::beast::Beast;
use crate::fauna::cave::CaveBound;
use crate::fauna::place::Spot;
use crate::space::Anchor;

/// Returns the chamber of the animal among `beasts` whose frame is `spot`, if it lives in a cave.
pub fn chamber<'a>(beasts: impl IntoIterator<Item = &'a Beast>, spot: &Spot) -> Option<CaveBound> {
    beasts
        .into_iter()
        .find(|beast| beast.spot == *spot && beast.cave.is_some())
        .and_then(|beast| beast.cave)
}

/// Returns a point of the floor of `cave` and its unit up, in the frame the cave is bound in.
pub fn plane(cave: &CaveBound) -> (Vec3, Vec3) {
    let point = Vec3::new(cave.center.x, cave.floor_y, cave.center.y);
    let up = Vec3::new(-cave.tilt.x, 1.0, -cave.tilt.y).normalize_or(Vec3::Y);
    (point, up)
}

/// Returns the floor of `cave`, bound in the frame `spot`, in render space through `anchor`.
pub fn rendered(cave: &CaveBound, spot: &Spot, anchor: &Anchor) -> (Vec3, Vec3) {
    let (point, up) = plane(cave);
    let turn = anchor.rotation_to_render(spot.rot);
    (anchor.to_render(spot.planet(point)), turn * up)
}
