//! The frame of a picture that fills a rounded container on a full screen over the blurred game,
//! such as the surface map in its panel. A picture is square and Bevy UI cuts children only to a
//! rectangle, so its corners would show past the rounded corners of the container. The frame is
//! a node the size of the container, drawn with the blur of the backdrop only outside its rounded
//! corners: there it shows the very pixels the backdrop shows, and inside it draws nothing.

use bevy::prelude::*;

use super::backdrop::{Backdrop, BlurMaterial};
use super::theme;
use crate::render::GameCamera;

/// Marks a frame, drawn with the blur of the backdrop outside its rounded corners only.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct BackdropFrame;

/// The material every frame shares: the blur of the backdrop with its frame flag set, or nothing
/// where there is no renderer.
#[derive(Resource, Debug, Clone, Default)]
pub struct FrameBlur(pub Option<Handle<BlurMaterial>>);

/// A frame over a picture that fills a panel, with the corners of a panel, [`theme::RADIUS_L`].
/// Spawn it as the child of the panel after the picture and its marks and before what must stay
/// on top: it covers the size of its parent and never takes the pointer. The parent must sit
/// straight on the blurred root, with no fill between them.
pub fn backdrop_frame() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..default()
    };
    (BackdropFrame, node, Pickable::IGNORE)
}

/// Returns the share of the light of the backdrop a frame shows at a pixel of which `inside` lies
/// inside its rounded corners: none inside, all outside, as the shader does.
pub fn frame_alpha(inside: f32) -> f32 {
    1.0 - inside.clamp(0.0, 1.0)
}

/// Builds the material of the frames from that of the backdrop, with the frame flag set.
fn build(
    backdrop: Res<Backdrop>,
    materials: Option<ResMut<Assets<BlurMaterial>>>,
    mut frame: ResMut<FrameBlur>,
) {
    let (Some(handle), Some(mut materials)) = (backdrop.0.as_ref(), materials) else {
        return;
    };
    let Some(mut blur) = materials.get(handle).cloned() else {
        return;
    };
    blur.params.z = 1.0;
    frame.0 = Some(materials.add(blur));
}

/// Gives a new frame the material while a game camera draws. Otherwise it draws nothing.
fn attach(
    mut commands: Commands,
    frame: Res<FrameBlur>,
    worlds: Query<(), With<GameCamera>>,
    fresh: Query<Entity, Added<BackdropFrame>>,
) {
    let Some(material) = frame.0.as_ref().filter(|_| !worlds.is_empty()) else {
        return;
    };
    for entity in &fresh {
        commands
            .entity(entity)
            .insert(MaterialNode(material.clone()));
    }
}

/// Registers the material of the frames, built after that of the backdrop.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<FrameBlur>()
        .add_systems(Startup, build.after(super::backdrop::build))
        .add_systems(Update, attach.run_if(any_with_component::<BackdropFrame>));
}
