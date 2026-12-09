//! The quest tracker: the current step of the quests as two lines over the game, its name and
//! what to do with the key as it is bound. It follows the rules of the HUD: no panel, the HUD
//! shadow, text in `TEXT`. It stands on the left edge under the coordinates, clear of the
//! compass, the crosshair, the minimap and the hotbar, shows only while the player controls
//! the game, and the guide hints setting hides it. Its [`Body`] holds the two lines: the HUD fades
//! it with the context, so it shows on the ground and in the ship and not in warp, and the guide
//! notice fades it in and out as the hints setting asks.

use bevy::prelude::*;

use super::progress::Progress;
use super::quest;
use crate::screens::{Screen, in_control};
use crate::settings::{GuideHints, Persistent, Settings};
use crate::ui::{Icon, KeyLine, OverWorld, Role, Tone, icon, key_words, text, theme};

/// Pixels from the top of the screen to the tracker: under the coordinates and the climate.
pub const TOP: f32 = 200.0;

/// Width in pixels of the tracker, in which its second line wraps.
pub const WIDTH: f32 = theme::span(5);

/// Marks the root of the tracker.
#[derive(Component)]
pub struct Tracker;

/// Marks the column of the two lines under the root of the tracker: what the HUD fades in and
/// out with the context.
#[derive(Component)]
pub struct Body;

/// Marks the line that names the current step.
#[derive(Component)]
pub struct StepName;

/// Marks the line that says what to do.
#[derive(Component)]
pub struct StepWords;

/// Returns true when the tracker shows: the player has `control`, the guide hints are not
/// `Never`, and a `step` is current. The notice itself fades in and out on top of this.
pub fn visible(control: bool, hints: GuideHints, step: bool) -> bool {
    control && hints != GuideHints::Never && step
}

/// The line that names the step: the icon of the quests and the place and name of the step.
fn heading(title: String) -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let name = (
        StepName,
        text(title, Role::Small, theme::TEXT),
        TextLayout::no_wrap(),
    );
    (row, children![icon(Icon::Route, Tone::Plain), name])
}

/// Spawns the tracker for the world being entered, hidden, with the current step written.
pub(super) fn spawn(progress: Res<Progress>, mut commands: Commands) {
    let step = quest::current(&progress);
    let title = step.map_or(String::new(), |step| quest::title(step, &progress));
    let words = step.map_or(KeyLine::from(""), |step| step.line());
    let root = Node {
        position_type: PositionType::Absolute,
        left: px(theme::HUD_EDGE),
        top: px(TOP),
        width: px(WIDTH),
        ..default()
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let said = (StepWords, key_words(words, theme::TEXT));
    let body = (Body, column, children![heading(title), said]);
    commands.spawn((
        Tracker,
        OverWorld,
        DespawnOnExit(Screen::Gameplay),
        root,
        Pickable::IGNORE,
        Visibility::Hidden,
        children![body],
    ));
}

/// Writes the current step when the journey changes.
pub(super) fn fill(
    progress: Res<Progress>,
    mut name: Single<&mut Text, With<StepName>>,
    mut words: Single<&mut KeyLine, With<StepWords>>,
) {
    let Some(step) = quest::current(&progress) else {
        return;
    };
    name.set_if_neq(Text(quest::title(step, &progress)));
    **words = step.line();
}

/// Shows the tracker while the player controls the game, the setting asks for it and a step is
/// current. `control` says the keyboard and the mouse drive the player or the ship.
pub(super) fn show(
    In(control): In<bool>,
    settings: Option<Res<Persistent<Settings>>>,
    progress: Res<Progress>,
    mut roots: Query<&mut Visibility, With<Tracker>>,
) {
    let hints = settings.map_or(GuideHints::default(), |settings| {
        settings.gameplay.guide_hints
    });
    let step = quest::current(&progress).is_some();
    let look = match visible(control, hints, step) {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut visibility in &mut roots {
        visibility.set_if_neq(look);
    }
}

/// Registers the tracker.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gameplay), spawn)
        .add_systems(
            Update,
            (
                fill.run_if(resource_changed::<Progress>),
                in_control.pipe(show),
            )
                .run_if(in_state(Screen::Gameplay)),
        );
}
