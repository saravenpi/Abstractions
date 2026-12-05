//! The harness of the chat tests: a headless app in play with the chat and its column, default
//! settings, and a record of the keys the game saw pressed.

use std::time::Duration;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy_persistent::StorageFormat;

use super::super::{column, plugin};
use crate::menus::Menu;
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};

/// The keys the game saw go down in `Update`, after the chat took its own.
#[derive(Resource, Debug, Default)]
pub struct Seen(pub Vec<KeyCode>);

/// Writes down every key the game sees go down this frame.
fn spy(keys: Res<ButtonInput<KeyCode>>, mut seen: ResMut<Seen>) {
    seen.0.extend(keys.get_just_pressed().copied());
}

/// Returns default settings stored in a scratch directory of their own for the test `tag`.
fn stored(tag: &str) -> Persistent<Settings> {
    let name = format!("abstractions-chat-{tag}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(dir.join("settings.toml"))
        .default(Settings::default())
        .build()
        .unwrap()
}

/// Builds a headless app in play, with the chat, its column and the spy of the keys.
pub fn app(tag: &str) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin));
    let frame = Duration::from_millis(16);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(frame))
        .insert_resource(stored(tag))
        .init_resource::<Seen>()
        .init_state::<Screen>()
        .init_state::<Menu>()
        .add_systems(Update, spy);
    plugin(&mut app);
    app.world_mut().spawn(column());
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Gameplay);
    app.update();
    app.update();
    app
}

/// Presses and releases one key, `code`, that the layout reads as `logical` and that types
/// `text`, over two frames.
pub fn press(app: &mut App, code: KeyCode, logical: Key, text: Option<&str>) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: logical.clone(),
            state,
            text: text
                .filter(|_| state == ButtonState::Pressed)
                .map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

/// Presses the letter or digit key `code`, which types `letter`.
pub fn letter(app: &mut App, code: KeyCode, letter: &str) {
    press(app, code, Key::Character(letter.into()), Some(letter));
}

/// Types each character of `words`, on a key that the game binds to nothing.
pub fn type_in(app: &mut App, words: &str) {
    for character in words.chars() {
        letter(app, KeyCode::F24, &character.to_string());
    }
}

/// Presses Enter or Escape, which type nothing.
pub fn tap(app: &mut App, code: KeyCode, logical: Key) {
    press(app, code, logical, None);
}
