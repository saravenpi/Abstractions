//! Tests of the toast of a hard landing: it says so, once per landing that hurt the ship, and
//! gives no number, since nothing reads or repairs the frame of the ship.

use bevy::ecs::message::Messages;
use bevy::prelude::*;

use super::feed::Heard;
use super::feed_world::landed;
use crate::ship::ShipEvent;
use crate::ui::{Icon, Toast, Weight};

/// A touchdown that leaves the damage as it was says nothing. One that adds damage is a warning
/// titled "Hard landing" with no second line and no percentage.
#[test]
fn a_hard_landing_says_so_without_a_number() {
    let mut app = App::new();
    app.init_resource::<Heard>()
        .add_message::<ShipEvent>()
        .add_message::<Toast>()
        .add_systems(Update, landed);
    for damage in [0.0, 0.3] {
        let event = ShipEvent::Touchdown { speed: 9.0, damage };
        app.world_mut().write_message(event);
        app.update();
    }
    let mut toasts = app.world_mut().resource_mut::<Messages<Toast>>();
    let told: Vec<Toast> = toasts.drain().collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].title, "Hard landing");
    assert_eq!(told[0].detail, None);
    assert_eq!(told[0].icon, Icon::ShipDamaged);
    assert_eq!(told[0].weight, Weight::Warn);
    assert!(!told[0].title.contains('%'));
}
