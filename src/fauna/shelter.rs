//! The habitat of the base as a shelter from the animals. A robot inside it is safe: no animal notices
//! it through the walls, none starts an attack on it, and no blow, wave or glob of an animal reaches it,
//! open door or not. The same rule holds for the robots of the other players, whose puppets stand in the
//! same render space on the machine that steers the animals.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::avatar::blow::Blow;
use crate::fauna::senses::Stance;
use crate::home::Base;
use crate::player::Player;
use crate::space::Anchor;

/// What tells whether a place is inside the habitat: the base, once found, and the render anchor.
#[derive(SystemParam)]
pub struct Shelter<'w> {
    /// The home base, once found.
    base: Option<Res<'w, Base>>,
    /// The render anchor.
    pub anchor: Res<'w, Anchor>,
}

impl Shelter<'_> {
    /// Returns true when the render position `at` is inside the habitat of the base.
    pub fn covers(&self, at: Vec3) -> bool {
        self.base
            .as_deref()
            .is_some_and(|base| base.shelters(&self.anchor, at))
    }
}

/// The blows of the animals on the local robot, sent only while the robot stands outside the habitat and
/// the blow lands outside it.
#[derive(SystemParam)]
pub struct Struck<'w, 's> {
    /// Blows on the local robot.
    blows: MessageWriter<'w, Blow>,
    /// The habitat the robot shelters in.
    pub shelter: Shelter<'w>,
    /// The local robot.
    robot: Query<'w, 's, &'static Transform, With<Player>>,
}

impl Struck<'_, '_> {
    /// Sends `blow` to the local robot, unless the robot or the point it lands on is inside the habitat.
    pub fn write(&mut self, blow: Blow) {
        let home = self
            .robot
            .single()
            .is_ok_and(|t| self.shelter.covers(t.translation));
        if !home && !self.shelter.covers(blow.at) {
            self.blows.write(blow);
        }
    }
}

/// Returns true when an animal in `stance` may start an attack on a robot `sheltered` in the habitat or
/// not: only one that attacks or stands its ground, and never on a robot indoors.
pub fn strikes(stance: Stance, sheltered: bool) -> bool {
    matches!(stance, Stance::Attack | Stance::Threaten) && !sheltered
}
