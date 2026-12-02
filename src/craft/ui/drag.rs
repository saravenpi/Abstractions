//! Dragging with the mouse: every cell an item can sit in carries a [`Spot`], and one system turns
//! what the mouse buttons do over the spots into [`Pointed`] messages. The pack screen and the
//! chest screen each read them and run their own deeds, so a click, a drag and the keys all end
//! in the same moves.
//!
//! - Press and release on one spot is a click.
//! - Press on a spot and release on another is a drop. With the right button it carries half a
//!   stack.
//! - Release away from every spot drops nothing.
//!
//! While the button is held away from where it went down, a picture of the item follows the
//! pointer.

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::armor::ArmorSlot;
use crate::craft::chest::{ChestWorld, OpenChest, codec};
use crate::craft::matter::Stuff;
use crate::craft::pack::Pack;
use crate::ui::theme;

/// Width and height in pixels of the picture that follows the pointer.
const GHOST: f32 = 40.0;

/// A cell an item can sit in, on the pack screen or the chest screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spot {
    /// A slot of the pack: the hotbar first, then the grid.
    Pack(usize),
    /// A worn armor slot.
    Armor(ArmorSlot),
    /// The slot of the backpack worn on the back.
    Back,
    /// A slot of the open chest.
    Chest(usize),
}

/// What the mouse did to the spots.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointed {
    /// A button went down and up on one spot.
    Click {
        /// The spot.
        at: Spot,
        /// Whether it was the right button.
        right: bool,
    },
    /// A button went down on one spot and up on another.
    Drop {
        /// Where the button went down.
        from: Spot,
        /// Where it went up.
        to: Spot,
        /// Whether it was the right button, which carries half a stack.
        half: bool,
    },
}

/// The drag under way, if a button is held over the spots.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Drag {
    /// Where the button went down, and which button.
    pub held: Option<(Spot, MouseButton)>,
    /// Whether the pointer has left that spot since.
    pub away: bool,
}

/// Marks the picture that follows the pointer.
#[derive(Component, Debug, Clone, Copy)]
pub struct Ghost;

/// What tells the picture of the item in a spot: the pack and the open chest.
#[derive(SystemParam)]
pub struct Sight<'w> {
    /// The pack.
    pack: Res<'w, Pack>,
    /// Every placed chest.
    chests: Option<Res<'w, ChestWorld>>,
    /// The chest that is open.
    open: Option<Res<'w, OpenChest>>,
}

impl Sight<'_> {
    /// Returns the picture of the item in `spot`, or nothing for an empty spot.
    fn preview(&self, spot: Spot) -> Option<ItemPreview> {
        match spot {
            Spot::Pack(at) => ItemPreview::from_slot(&self.pack, self.pack.grid.get(at)?.as_ref()?),
            Spot::Armor(slot) => {
                let entry = self.pack.equipped_armor(slot)?;
                Some(ItemPreview::Armor {
                    slot: entry.slot,
                    mineral: entry.mineral,
                    shielded: entry.shielded,
                })
            }
            Spot::Back => {
                let bag = self.pack.backpack?;
                Some(ItemPreview::from_stuff(&Stuff::Backpack(bag)))
            }
            Spot::Chest(at) => {
                let id = self.open.as_ref()?.id?;
                let prop = self.chests.as_ref()?.chests.find(id)?;
                codec::preview(prop.slots.get(at)?.as_ref()?)
            }
        }
    }
}

/// Follows the mouse buttons over the spots: a press starts a drag, and the release ends it as a
/// click on the same spot, a drop on another one, or nothing away from every spot.
pub(crate) fn track(
    buttons: Res<ButtonInput<MouseButton>>,
    spots: Query<(&Spot, &Hovered)>,
    mut drag: ResMut<Drag>,
    mut pointed: MessageWriter<Pointed>,
) {
    let mut hovered = spots.iter().filter(|(_, hovered)| hovered.get());
    let over = hovered.next().map(|(spot, _)| *spot);
    let Some((from, button)) = drag.held else {
        let pressed = [MouseButton::Left, MouseButton::Right]
            .into_iter()
            .find(|button| buttons.just_pressed(*button));
        if let (Some(button), Some(spot)) = (pressed, over) {
            *drag = Drag {
                held: Some((spot, button)),
                away: false,
            };
        }
        return;
    };
    if buttons.pressed(button) {
        drag.away |= over != Some(from);
        return;
    }
    *drag = Drag::default();
    let right = button == MouseButton::Right;
    match over {
        Some(to) if to == from => pointed.write(Pointed::Click { at: from, right }),
        Some(to) => pointed.write(Pointed::Drop {
            from,
            to,
            half: right,
        }),
        None => return,
    };
}

/// Run condition: a drag is under way, or its picture is still shown.
pub(crate) fn showing(drag: Res<Drag>, ghosts: Query<(), With<Ghost>>) -> bool {
    drag.held.is_some() || !ghosts.is_empty()
}

/// Shows the picture of the dragged item beside the pointer once it left its spot, moves it with
/// the pointer, and removes it when the drag ends. It sits down and right of the pointer, so the
/// pointer always rests on the cell under it.
pub(crate) fn ghost(
    drag: Res<Drag>,
    sight: Sight,
    (windows, scale): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>),
    mut ghosts: Query<(Entity, &mut Node), With<Ghost>>,
    mut commands: Commands,
) {
    let item = drag
        .held
        .filter(|_| drag.away)
        .and_then(|(from, _)| sight.preview(from));
    let cursor = windows.iter().find_map(Window::cursor_position);
    let (Some(item), Some(cursor)) = (item, cursor) else {
        for (entity, _) in &ghosts {
            commands.entity(entity).despawn();
        }
        return;
    };
    let at = cursor / scale.0.max(f32::EPSILON) + Vec2::splat(theme::S2);
    if let Some((_, mut node)) = ghosts.iter_mut().next() {
        (node.left, node.top) = (px(at.x), px(at.y));
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(at.x),
        top: px(at.y),
        ..default()
    };
    let over = (GlobalZIndex(i32::MAX - 2), Pickable::IGNORE);
    commands.spawn((
        Ghost,
        node,
        over,
        children![preview_badge(item, GHOST, false)],
    ));
}

/// Ends the drag when a screen closes, so nothing is carried into the next one.
pub(crate) fn release(mut drag: ResMut<Drag>) {
    *drag = Drag::default();
}
