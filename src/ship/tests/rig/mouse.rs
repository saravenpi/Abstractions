//! The mouse of the rig: buttons pressed and let go like a player clicks them.

use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;

use super::Game;
use crate::player::SECONDARY;

impl Game {
    /// Sends a press of `button` when `down`, else its release, as the window would.
    pub fn mouse(&mut self, button: MouseButton, down: bool) {
        let state = [ButtonState::Released, ButtonState::Pressed][usize::from(down)];
        self.app.world_mut().write_message(MouseButtonInput {
            button,
            state,
            window: Entity::PLACEHOLDER,
        });
    }

    /// Clicks the use button, the right mouse button: pressed for one frame, then let go, which
    /// the game reads on the next frame.
    pub fn use_click(&mut self) {
        self.mouse(SECONDARY, true);
        self.step(1);
        self.mouse(SECONDARY, false);
    }
}
