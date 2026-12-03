//! Tests that the picture of the held slot of the hotbar of the game stays shown: it is set and
//! opaque in the frame its slot is drawn, across drawing and stowing the held gun, a pack touched
//! with no change to show, which keeps the very same picture, and a change of the rounds loaded.

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use super::bar_view::Shown;
use super::hotbar::{Hotbar, fill};
use super::models::ItemPreview;
use super::render3d::{Preview3d, paint_previews};
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::player::Squared;

/// Returns an app with a hotbar whose held first slot holds a gun, and the systems that draw the
/// slots and paint their pictures.
fn app() -> App {
    let mut pack = Pack::default();
    pack.keep_gun(KINDS[0], Mineral::Flint)
        .expect("room for a gun");
    pack.bar.select(0);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .insert_resource(pack)
        .init_resource::<Squared>()
        .add_systems(Update, (fill, paint_previews).chain());
    app.world_mut()
        .spawn((Hotbar, Shown::default(), Node::default()));
    app
}

/// Returns the picture of the gun in the hotbar after one more frame: its entity, and whether
/// its image is set, kept in the assets and drawn opaque.
fn after_frame(app: &mut App) -> (Entity, bool) {
    app.update();
    let gun = ItemPreview::Gun(KINDS[0], Mineral::Flint);
    let world = app.world_mut();
    let mut previews = world.query::<(Entity, &Preview3d, &ImageNode)>();
    let found: Vec<_> = previews
        .iter(world)
        .filter(|(_, preview, _)| preview.item == gun)
        .map(|(entity, _, image)| (entity, image.image.clone(), image.color))
        .collect();
    assert_eq!(found.len(), 1, "one picture of the gun");
    let (entity, image, color) = found[0].clone();
    let kept = world.resource::<Assets<Image>>().contains(image.id());
    (entity, kept && color == Color::WHITE)
}

/// Sets whether the held gun is in the hands.
fn draw(app: &mut App, drawn: bool) {
    let mut squared = app.world_mut().resource_mut::<Squared>();
    squared.drawn = drawn;
}

/// The picture of the held gun is shown in the frame its slot is drawn, after the gun is drawn
/// and after it is stowed.
#[test]
fn the_held_picture_shows_across_draw_and_stow() {
    let mut app = app();
    assert!(after_frame(&mut app).1, "first frame");
    draw(&mut app, true);
    assert!(after_frame(&mut app).1, "drawn");
    draw(&mut app, false);
    assert!(after_frame(&mut app).1, "stowed");
}

/// A pack marked changed with nothing new to show, as a held gun did every frame, keeps the very
/// same picture; a change of the rounds loaded draws the slot again with its picture shown.
#[test]
fn the_held_picture_survives_a_touched_pack_and_new_rounds() {
    let mut app = app();
    let (first, shown) = after_frame(&mut app);
    assert!(shown);
    for _ in 0..3 {
        app.world_mut().resource_mut::<Pack>().set_changed();
        assert_eq!(after_frame(&mut app), (first, true));
    }
    let mut pack = app.world_mut().resource_mut::<Pack>();
    let id = pack.guns[0].id;
    pack.gun_mut(id).expect("the gun").loaded = 1;
    let (again, shown) = after_frame(&mut app);
    assert!(shown && again != first);
}
