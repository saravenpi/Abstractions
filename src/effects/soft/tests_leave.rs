//! Tests of the sheet when the anchor leaves the surface frame: no mist hangs frozen in the view.

use bevy::prelude::*;

use super::material::Sheet;
use super::pool::Soft;
use super::{Look, Puff, leave};
use crate::space::{Anchor, Frame};

/// The ship leaves the surface frame under its spray mist: on the next frame every sprite has ended
/// and the sheet is hidden.
#[test]
fn the_sheet_clears_when_the_surface_frame_is_left() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).insert_resource(Anchor {
        frame: Frame::System(Default::default()),
        origin: Default::default(),
        rotation: Default::default(),
        flat: false,
    });
    let mist = Puff {
        at: Vec3::Y,
        velocity: Vec3::X * 20.0,
        radius: 2.0,
        grow: 2.0,
        life: 0.9,
        colour: [0.9; 3],
        alpha: 0.45,
        ground: (Vec3::ZERO, Vec3::Y),
        look: Look::Gas,
    };
    let mut soft = Soft::default();
    soft.start(&mist, Vec3::ZERO);
    soft.shown = true;
    app.insert_resource(soft);
    let sheet = app.world_mut().spawn((Sheet, Visibility::Inherited)).id();
    leave(&mut app);
    app.update();
    let world = app.world();
    assert_eq!(world.resource::<Soft>().live(), 0);
    assert!(!world.resource::<Soft>().shown);
    assert_eq!(world.get::<Visibility>(sheet), Some(&Visibility::Hidden));
}
