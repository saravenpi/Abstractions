//! The live picture of the robot on the pack screen: a second robot body, built from the shared
//! look of every body, stands on a render layer of its own in front of a camera that draws into
//! a small image, and turns slowly. The screen shows the image.
//!
//! The doll is a puppet as the robots of other players are, so it is posed and painted by the
//! same systems. It hangs from the stage, so nothing takes it for a player standing in the world.
//! It wears what the pack says the robot wears: [`dress`] copies the [`Outfit`] of the pack to
//! it, and the body hangs the armor and the backpack on its segments, on the layer of the doll.
//! Its camera, its light and its ambient light are its own: the picture reads the same by day,
//! by night and in a cave.
//!
//! The stage is built in two steps, because the robot and the image come from different stores:
//! [`stage`] makes the image, the camera and the light, then [`body`] stands the robot on it.

use bevy::app::Propagate;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::image::ImageSampler;
use bevy::light::AmbientLight;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::{Msaa, Tonemapping};

use super::Workshop;
use super::tune::{
    DOLL_AMBIENT, DOLL_DISTANCE, DOLL_FOV, DOLL_LAYER, DOLL_LIGHT, DOLL_MIDDLE, DOLL_PIXELS,
    DOLL_TURN,
};
use crate::avatar::{Looks, Outfit, Stock, puppet};
use crate::craft::pack::Pack;

/// Marks the node of the pack screen that shows the picture of the doll.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DollView;

/// The root of the stage, with the image its camera draws into.
#[derive(Component, Debug, Clone)]
pub struct Stage(pub Handle<Image>);

/// Marks what the doll stands on, which turns.
#[derive(Component, Debug, Clone, Copy)]
pub struct Pivot;

/// Marks a pivot that has no robot on it yet.
#[derive(Component, Debug, Clone, Copy)]
pub struct Bare;

/// Marks the root of the body of the doll.
#[derive(Component, Debug, Clone, Copy)]
pub struct Doll;

/// Returns the camera on the doll: it draws only the layer of the doll into `image`, see-through
/// where the doll is not, from the front at the height of its middle.
fn camera(image: Handle<Image>) -> impl Bundle {
    let camera = Camera {
        order: -2,
        clear_color: ClearColorConfig::Custom(Color::NONE),
        ..default()
    };
    let lens = Projection::Perspective(PerspectiveProjection {
        fov: DOLL_FOV,
        near: 0.1,
        far: 2.0 * DOLL_DISTANCE,
        ..default()
    });
    let middle = Vec3::Y * DOLL_MIDDLE;
    let eye = Transform::from_xyz(0.0, DOLL_MIDDLE, -DOLL_DISTANCE).looking_at(middle, Vec3::Y);
    let ambient = AmbientLight {
        brightness: DOLL_AMBIENT,
        ..default()
    };
    (
        (Camera3d::default(), camera, RenderTarget::from(image)),
        (lens, eye, ambient, RenderLayers::layer(DOLL_LAYER)),
        (Msaa::Off, Tonemapping::TonyMcMapface),
    )
}

/// Returns the light on the doll: from above its left shoulder, with no shadow, on its layer only.
fn light() -> impl Bundle {
    let sun = DirectionalLight {
        illuminance: DOLL_LIGHT,
        shadow_maps_enabled: false,
        ..default()
    };
    let from = Transform::from_xyz(-1.5, 2.0, -3.0).looking_at(Vec3::ZERO, Vec3::Y);
    (sun, from, RenderLayers::layer(DOLL_LAYER))
}

/// Builds the stage when the pack screen shows a doll and none stands yet: the image, the camera,
/// the light and a bare pivot. It is despawned with the screen.
pub(super) fn stage(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (width, height) = DOLL_PIXELS;
    let mut picture = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    picture.sampler = ImageSampler::nearest();
    let image = images.add(picture);
    let pivot = (Pivot, Bare, Transform::default(), Visibility::default());
    commands.spawn((
        (Name::new("Pack doll"), Stage(image.clone())),
        (Transform::default(), Visibility::default()),
        DespawnOnExit(Workshop::Open),
        children![camera(image), light(), pivot],
    ));
}

/// Stands a robot on every bare pivot, on the layer of the doll alone. A body is put on the game
/// and mirror layers when it is spawned: the layer given here replaces them, since it is set after.
pub(super) fn body(
    mut commands: Commands,
    mut stock: Stock,
    looks: Res<Looks>,
    bare: Query<Entity, With<Bare>>,
) {
    for pivot in &bare {
        let root = puppet(&mut commands, &mut stock, &looks, Some(pivot));
        let layer = Propagate(RenderLayers::layer(DOLL_LAYER));
        commands
            .entity(root)
            .insert((Name::new("Doll"), Doll, layer));
        commands.entity(pivot).remove::<Bare>();
    }
}

/// Dresses the doll in the armor and the backpack the pack says the robot wears, when they
/// changed. The pieces are children of its segments, so they take the layer of the doll.
pub(super) fn dress(pack: Res<Pack>, mut dolls: Query<&mut Outfit, With<Doll>>) {
    let worn = Outfit::of(&pack);
    for mut outfit in &mut dolls {
        outfit.set_if_neq(worn);
    }
}

/// Turns the doll slowly about its height.
pub(super) fn turn(time: Res<Time>, mut pivots: Query<&mut Transform, With<Pivot>>) {
    for mut pivot in &mut pivots {
        pivot.rotate_y(DOLL_TURN * time.delta_secs());
    }
}

/// Gives the node of the pack screen the image of the stage, once both exist.
pub(super) fn show(
    stages: Query<&Stage>,
    views: Query<Entity, (With<DollView>, Without<ImageNode>)>,
    mut commands: Commands,
) {
    let Some(Stage(image)) = stages.iter().next() else {
        return;
    };
    for view in &views {
        commands.entity(view).insert(ImageNode::new(image.clone()));
    }
}

/// Registers the doll: its stage while the pack screen shows it and the stores it needs exist,
/// its robot, what it wears, its turn and its picture on the screen.
pub(super) fn plugin(app: &mut App) {
    let wanted = any_with_component::<DollView>
        .and_then(not(any_with_component::<Stage>))
        .and_then(resource_exists::<Assets<Image>>);
    let bodies = any_with_component::<Bare>
        .and_then(resource_exists::<Looks>)
        .and_then(resource_exists::<Assets<Mesh>>)
        .and_then(resource_exists::<Assets<StandardMaterial>>);
    let unseen = any_match_filter::<(With<DollView>, Without<ImageNode>)>;
    let dressed = any_with_component::<Doll>.and_then(resource_exists::<Pack>);
    app.add_systems(
        Update,
        (
            stage.run_if(wanted),
            body.run_if(bodies),
            dress.run_if(dressed),
            show.run_if(any_with_component::<Stage>.and_then(unseen)),
            turn.run_if(any_with_component::<Pivot>),
        )
            .chain()
            .run_if(in_state(Workshop::Open)),
    );
}
