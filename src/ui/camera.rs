//! The overlay camera that draws all UI above the low-resolution 3D view.

use bevy::camera::CameraOutputMode;
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy::window::PrimaryWindow;

use crate::render::{Fit, GameCamera, LowRes};
use crate::settings::{InterfaceSize, Persistent, Settings, hud_factor};

/// Marks the UI overlay camera.
#[derive(Component)]
pub struct UiCamera;

/// True while the HUD over the game is what the interface shows: the player controls the game and
/// no menu is open. The HUD size applies to the whole interface then, so every element of the HUD,
/// placed over the world or on an edge, takes it alike.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HudShown(pub bool);

/// Marks the full-window image that shows the game camera behind all UI.
#[derive(Component)]
pub struct WorldView;

/// Spawns the overlay camera and the world view. The camera clears the window and its own layer every frame.
///
/// The camera draws without multisampling: it draws only the interface and the game image, which
/// need none, and a multisampled target at window size would cost four samples per window pixel.
pub(super) fn spawn_camera(mut commands: Commands, low: Res<LowRes>) {
    commands.spawn((
        UiCamera,
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::Default,
            },
            ..default()
        },
        Msaa::Off,
        IsDefaultUiCamera,
    ));
    commands.spawn((
        WorldView,
        ImageNode::new(low.0.clone()),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(i32::MIN),
        Pickable::IGNORE,
        Visibility::Hidden,
    ));
}

/// Shows the world view only while a game camera renders into it.
pub(super) fn sync_output(
    worlds: Query<(), With<GameCamera>>,
    mut view: Single<&mut Visibility, With<WorldView>>,
) {
    let wanted = match worlds.is_empty() {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    };
    view.set_if_neq(wanted);
}

/// Window height in logical pixels the interface is designed for.
pub const REFERENCE_HEIGHT: f32 = 720.0;

/// Returns the interface scale for a window `height` logical pixels high: 1 at the 720 pixel
/// reference, 0.75 at the smallest supported window, 3 at most.
pub fn ui_scale_for(height: f32) -> f32 {
    (height / REFERENCE_HEIGHT).clamp(0.75, 3.0)
}

/// Narrowest window, in logical pixels, the settings page fits at any scale: the scale never
/// leaves less than this across, so the player can always get back to the step they chose.
pub const MIN_WIDTH: f32 = 960.0;

/// Returns the interface scale of a window `window` logical pixels large at the step `size`: the
/// scale of the window height times the factor of the step, on a multiple of a quarter so every
/// size of the type scale, 16, 20, 32 and 72 pixels, lands on whole pixels, held to what leaves
/// [`MIN_WIDTH`] across and within 0.75 to 3.
pub fn ui_scale(window: Vec2, size: InterfaceSize) -> f32 {
    let wanted = (ui_scale_for(window.y) * size.factor() * 4.0).round() / 4.0;
    let room = (window.x / MIN_WIDTH * 4.0).floor() / 4.0;
    wanted.min(room).clamp(0.75, 3.0)
}

/// Returns the interface scale of a window `window` logical pixels large at the step `size` while
/// the HUD shows at the HUD size `hud`, a factor: [`ui_scale`] times `hud`, on a multiple of a
/// quarter so the type scale stays on whole pixels, and at least a half.
pub fn hud_scale(window: Vec2, size: InterfaceSize, hud: f32) -> f32 {
    (ui_scale(window, size) * hud * 4.0).round().max(2.0) / 4.0
}

/// Shows the game image across the window at the whole scale of its [`Fit`], its overflow cut off
/// evenly on both sides, and keeps the interface scale current: that of the menus, or that of the
/// HUD while the HUD shows.
pub(super) fn frame_view(
    window: Single<&Window, With<PrimaryWindow>>,
    mut view: Single<&mut ImageNode, With<WorldView>>,
    mut scale: ResMut<UiScale>,
    settings: Option<Res<Persistent<Settings>>>,
    hud: Option<Res<HudShown>>,
) {
    let render_scale = settings
        .as_deref()
        .map_or(1.0, |settings| settings.graphics.render_scale.factor());
    let play = settings.map(|settings| (settings.gameplay.interface, settings.gameplay.hud_size));
    let (size, percent) = play.unwrap_or((InterfaceSize::Normal, 100));
    let shown = Some(Fit::of(window.physical_size(), render_scale).shown());
    let window = Vec2::new(window.width(), window.height());
    let wanted = match hud.is_some_and(|hud| hud.0) {
        true => hud_scale(window, size, hud_factor(percent)),
        false => ui_scale(window, size),
    };
    if scale.0 != wanted {
        scale.0 = wanted;
    }
    if view.rect != shown {
        view.rect = shown;
    }
}
