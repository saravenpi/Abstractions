//! Tests of the flashlight: its light is a few hundred lumens in a cone of about 30 degrees, the
//! right mouse button lights it and puts it out, and it burns its cells down to the last.

use bevy::prelude::*;

use super::power::{Beam, PERCENT_JOULES, charged, spend, switched};
use super::tune::FULL;
use super::{Flashlight, douse, show, spot, toggle};
use crate::craft::matter::{CELL_JOULES, Device, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::player::Secondary;
use crate::space::{Location, Travel};
use crate::universe::BodyId;

/// Returns a pack holding a flashlight in its held slot and `cells` lead cells.
fn holding(cells: u16) -> Pack {
    let mut pack = Pack::default();
    let flashlight = Device::Flashlight;
    pack.grid[0] = Some(SlotEntry::Stack {
        stuff: Stuff::Device(flashlight),
        material: flashlight.material(),
        count: 1,
    });
    pack.bar.held = 0;
    if cells > 0 {
        pack.add_stack(Stuff::Device(Device::Cell), Device::Cell.material(), cells);
    }
    pack
}

/// Returns the lumens the beam of `light` carries: Bevy's point power times the share of the
/// sphere its cone covers.
fn beam_lumens(light: &SpotLight) -> f32 {
    light.intensity * (1.0 - light.outer_angle.cos()) / 2.0
}

/// The beam carries a few hundred lumens in a cone of 25 to 35 degrees with a softer edge, and
/// its range is where the inverse square law brings its middle down to about a lux.
#[test]
fn the_beam_is_a_hand_flashlight() {
    let light = spot();
    let lumens = beam_lumens(&light);
    assert!((200.0..=500.0).contains(&lumens), "{lumens} lm");
    let cone = (2.0 * light.outer_angle).to_degrees();
    assert!((25.0..=35.0).contains(&cone), "{cone} degrees");
    assert!(light.inner_angle < light.outer_angle);
    let candela = light.intensity / (4.0 * std::f32::consts::PI);
    let edge = candela / (light.range * light.range);
    assert!(
        (0.5..=2.0).contains(&edge),
        "{edge} lux at {} m",
        light.range
    );
}

/// A press of the right mouse button with the flashlight in hand puts in a cell and spawns its
/// spot light, and the next press puts it out and takes the light away.
#[test]
fn the_right_button_lights_it_and_puts_it_out() {
    let mut app = App::new();
    app.insert_resource(holding(2))
        .insert_resource(Secondary::Hand)
        .init_resource::<Beam>()
        .add_systems(Update, (toggle, show).chain());
    app.update();
    let mut lights = app
        .world_mut()
        .query_filtered::<&SpotLight, With<Flashlight>>();
    let lit: Vec<SpotLight> = lights.iter(app.world()).copied().collect();
    assert_eq!(lit.len(), 1);
    assert!(beam_lumens(&lit[0]) > 200.0);
    let pack = app.world().resource::<Pack>();
    assert_eq!(pack.cell, FULL);
    assert_eq!(pack.count_of(&Stuff::Device(Device::Cell)), 1);
    app.update();
    assert!(!app.world().resource::<Beam>().on);
    assert_eq!(lights.iter(app.world()).count(), 0);
}

/// A flashlight with no cell, or not in the hand, does not light.
#[test]
fn it_needs_a_cell_and_a_hand() {
    let mut empty = holding(0);
    assert!(!switched(false, &mut empty));
    let mut stowed = holding(1);
    stowed.bar.held = 3;
    assert!(!switched(false, &mut stowed));
    assert_eq!(stowed.count_of(&Stuff::Device(Device::Cell)), 1);
}

/// A cell lasts its stored energy at the drawn power, one percent at a time, then the next cell
/// goes in, and the light dies with the last one.
#[test]
fn it_burns_its_cells_to_the_last() {
    let mut pack = holding(2);
    assert!(charged(&mut pack));
    let mut spent = CELL_JOULES - PERCENT_JOULES / 2.0;
    assert!(spend(&mut spent, &mut pack));
    assert_eq!(pack.cell, 1);
    spent += PERCENT_JOULES;
    assert!(spend(&mut spent, &mut pack));
    assert_eq!(pack.cell, FULL);
    assert_eq!(pack.count_of(&Stuff::Device(Device::Cell)), 0);
    spent = CELL_JOULES;
    assert!(!spend(&mut spent, &mut pack));
    assert_eq!(pack.cell, 0);
}

/// Boarding a ship puts the flashlight out and despawns its light.
#[test]
fn boarding_a_ship_puts_the_flashlight_out() {
    let mut app = App::new();
    app.insert_resource(Beam { on: true })
        .insert_resource(Location {
            body: BodyId::default(),
            travel: Travel::InShip,
        })
        .add_systems(Update, (douse, show).chain());
    app.update();
    assert!(!app.world().resource::<Beam>().on);
    let mut lights = app.world_mut().query_filtered::<Entity, With<Flashlight>>();
    assert_eq!(lights.iter(app.world()).count(), 0);
}
