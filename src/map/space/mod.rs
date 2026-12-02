//! The 3D view of space: the charts of a system, a galaxy and the universe seen through one
//! camera that turns around its focus, slides and zooms without a stop from a moon out to the
//! galaxies.
//!
//! The view draws the rows of the chart of the board computer, so the list, the search, the
//! selection and the course are the ones of the flat chart, which one key brings back.
//! Everything is a node of the interface placed by the perspective of the camera: a body is a
//! flat square at its place in the universe, at its true size once that is larger than its
//! mark, an orbit and the course are rows of points. No camera of the engine and no shader
//! are involved, so the view costs nothing while the map is closed.

mod draw;
mod eye;
mod hand;
mod layer;
mod lines;
mod marks;
mod mode;
mod orbit;
#[cfg(test)]
mod rig;
mod shift;
mod tune;

pub use draw::Spots;
pub use layer::{show, space_layer};
pub use mode::{flat_chart, fresh, in_space};
pub use orbit::Orbit;

use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;

use super::level::charting;

/// The systems of the 3D view, in the order of one frame: its keys, the hands, the camera and
/// the level it shows, then the picture.
pub(super) fn systems() -> impl IntoScheduleConfigs<ScheduleSystem, ()> {
    let hands = (hand::aim, hand::press, hand::pan, hand::zoom).chain();
    let camera = (
        orbit::frame,
        orbit::follow,
        shift::shift,
        shift::travel,
        orbit::ease,
    )
        .chain();
    let picture = (
        draw::balls,
        draw::names,
        lines::rings,
        lines::course,
        marks::marks,
    )
        .chain();
    let view = (hands, camera, picture).chain().run_if(in_space);
    (mode::keys.run_if(charting), view).chain()
}
