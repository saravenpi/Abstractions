//! The hatch: what the ship tells the rest of the game about boarding, for a prompt and for the
//! canopy.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Dock;
use crate::avatar::Avatar;
use crate::avatar::strike::Held;
use crate::craft::Pack;
use crate::player::{Aimable, Player, Verb};
use crate::ship::Ship;
use crate::sim::PlayerId;

/// Farthest from the robot, in metres, the aim may land on the hull and the ship still be boarded:
/// the hull stands higher than the robot, and its hatch is under the canopy.
const BOARD_REACH: f32 = 3.5;

/// What the hand of the local robot holds, and whether a tool in it is drawn or slung on the back.
#[derive(SystemParam)]
pub struct Hand<'w, 's> {
    /// The pack, whose held slot says what is in the hand.
    pack: Option<Res<'w, Pack>>,
    /// The hands of every body, with the player each belongs to.
    bodies: Query<'w, 's, (&'static Held, &'static ChildOf), With<Avatar>>,
    /// The id of every player, to find the local robot among the bodies.
    ids: Query<'w, 's, &'static PlayerId, With<Player>>,
}

impl Hand<'_, '_> {
    /// Returns true when the hand holds something that takes the right mouse button.
    fn takes_right(&self) -> bool {
        let drawn = self.bodies.iter().any(|(held, of)| {
            held.out
                && self
                    .ids
                    .get(of.parent())
                    .is_ok_and(|id| *id == PlayerId::LOCAL)
        });
        self.pack
            .as_deref()
            .is_some_and(|pack| pack.held_takes_right(drawn))
    }
}

/// Whether the player on foot stands at the hatch of the landed ship, where the right mouse button
/// works, and whether the pilot waits for the ground beside it. The ship refreshes it every
/// frame of play; anything may read it, for a prompt.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Hatch {
    /// True while the right mouse button would seat the player.
    pub near: bool,
    /// True while the pilot of the landed ship cannot step out: no ground collider is loaded
    /// beside the hatch yet.
    pub waiting: bool,
    /// True while the player on foot stands at the hatch of a ship whose two seats are taken,
    /// so the right mouse button does nothing.
    pub full: bool,
}

impl Hatch {
    /// Returns the hatch of a ship the player is `near` enough to board, with nothing else to say.
    pub fn near(near: bool) -> Self {
        Self {
            near,
            ..Self::default()
        }
    }
}

/// Run condition: the player on foot stands at the hatch of the landed ship.
pub fn near_hatch(hatch: Option<Res<Hatch>>) -> bool {
    hatch.is_some_and(|hatch| hatch.near)
}

/// Makes the ship a thing to aim at, boarded by aiming at its hull.
pub fn aimable(add: On<Add<Ship>>, mut commands: Commands) {
    let aim = Aimable::new(Verb::Board).within(BOARD_REACH);
    commands.entity(add.entity).insert(aim);
}

/// Returns whether the local ship can be boarded by the player on foot, and then whether a press
/// boards it: nothing out of reach, true once it is aimed at from `near`, and true with no aim for
/// an `owned` ship that hangs in the air of the world the player walks on with nothing else under
/// the crosshair and nothing in the hand that takes the right mouse button, which is boarded from
/// where the player stands. A gun keeps that button to aim, a drawn tool to strike, a chest to be
/// placed.
pub(super) fn hail(
    dock: &Dock,
    (ship, hull): (&Ship, Entity),
    near: bool,
    owned: bool,
) -> Option<bool> {
    let here = dock.anchor.frame == ship.frame;
    let bare = !dock.hand.takes_right();
    let aloft = owned && !ship.landed && here && bare && dock.aim.entity.is_none();
    (near || aloft).then(|| aloft || dock.aim.is(hull))
}
