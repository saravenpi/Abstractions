//! The rounded corners of the minimap. The square and its blurred backdrop are rounded by their
//! own radius. The image of the ground moves and turns under the square, so its own corners are
//! not the square's: once a renderer can draw it, the ground is drawn with [`RoundedImage`], cut
//! to the square where it sits on the screen. The marks need no cut: a mark waits on the rim
//! [`super::view::INSET`] inside the square, clear of the curve of a corner.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

use super::scope::Scope;
use super::widget::{Pane, Part};
use crate::ui::RoundedImage;

/// Draws a new ground with the rounded picture of its image in place of the plain image.
pub fn attach(
    mut commands: Commands,
    scope: Res<Scope>,
    mut materials: ResMut<Assets<RoundedImage>>,
    grounds: Query<(Entity, &Part), With<ImageNode>>,
) {
    for (entity, _) in grounds.iter().filter(|(_, part)| **part == Part::Ground) {
        let material = RoundedImage {
            window: Vec4::ZERO,
            radius: Vec4::ZERO,
            image: scope.image.clone(),
        };
        let rounded = MaterialNode(materials.add(material));
        commands
            .entity(entity)
            .remove::<ImageNode>()
            .insert(rounded);
    }
}

/// Keeps the window of the rounded ground on the square as it sits on the screen, and has the
/// material take its image again after each repaint: a material does not follow its image.
pub fn follow(
    scope: Res<Scope>,
    mut painted: MessageReader<AssetEvent<Image>>,
    mut materials: ResMut<Assets<RoundedImage>>,
    panes: Query<(&ComputedNode, &UiGlobalTransform), With<Pane>>,
    grounds: Query<&MaterialNode<RoundedImage>>,
) {
    let repainted = painted.read().any(|event| event.is_modified(&scope.image));
    let Ok((node, at)) = panes.single() else {
        return;
    };
    let (window, radius) =
        RoundedImage::window(at.translation, node.size, node.border_radius.top_left.x);
    for ground in &grounds {
        let held = materials
            .get(&ground.0)
            .map(|m| (m.window, m.radius, m.image.id()));
        if (repainted || held != Some((window, radius, scope.image.id())))
            && let Some(mut material) = materials.get_mut(&ground.0)
        {
            (material.window, material.radius) = (window, radius);
            material.image = scope.image.clone();
        }
    }
}
