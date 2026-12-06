//! Gameplay screen: crosshair, the pause key and the key that hides the interface.

use bevy::prelude::*;

use super::{Screen, in_control, playing};
use crate::computer::Computer;
use crate::menus::Menu;
use crate::settings::{Persistent, Settings};
use crate::space::{Location, Travel};
use crate::ui::WorldView;
use crate::ui::crosshair::{Part, centre, drawn};

/// Marks the crosshair dot.
#[derive(Component)]
struct Crosshair;

/// Spawns the crosshair dot at the centre of the screen, at the size and in the colour of the
/// crosshair options, the defaults in a rig without settings.
fn enter(mut commands: Commands, settings: Option<Res<Persistent<Settings>>>) {
    let look = settings.map_or_else(Default::default, |saved| saved.gameplay.crosshair);
    commands.spawn((
        DespawnOnExit(Screen::Gameplay),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
        children![(
            centre(),
            children![(
                Crosshair,
                Part::Dot,
                drawn(Part::Dot, look, false),
                Visibility::Hidden,
            )],
        )],
    ));
}

/// The node, the fill and the edge of the crosshair dot.
type Dot = (
    &'static mut Node,
    &'static mut BackgroundColor,
    &'static mut Outline,
);

/// Draws the crosshair dot again when the settings change.
fn restyle(settings: Res<Persistent<Settings>>, mut dots: Query<Dot, With<Crosshair>>) {
    let (place, fill, edge) = drawn(Part::Dot, settings.gameplay.crosshair, false);
    for (mut node, mut back, mut line) in &mut dots {
        node.set_if_neq(place.clone());
        back.set_if_neq(fill);
        line.set_if_neq(edge);
    }
}

/// Opens the pause menu on Escape.
///
/// It runs only while the board computer, the field guide and the chat are closed. They close on
/// the same key, and their state changes one frame later, so one press never does both.
fn open_pause(keys: Res<ButtonInput<KeyCode>>, mut menu: ResMut<NextState<Menu>>) {
    if keys.just_pressed(KeyCode::Escape) {
        menu.set(Menu::Pause);
    }
}

/// Shows the crosshair only on foot, while the player controls the game.
fn crosshair_visibility(
    In(control): In<bool>,
    location: Option<Res<Location>>,
    mut dots: Query<&mut Visibility, With<Crosshair>>,
) {
    let on_foot = location.is_none_or(|location| location.travel == Travel::OnFoot);
    let wanted = match control && on_foot {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut visibility in &mut dots {
        visibility.set_if_neq(wanted);
    }
}

/// The key that hides the interface and shows it again, for a clean view or a screenshot.
pub const HIDE_KEY: KeyCode = KeyCode::F1;

/// Whether the player hid the interface. It is the one switch for every interface layer: the
/// HUD, the markers over the world, the prompts, the hotbar, the crosshair, the frame rate and
/// the tooltips. Menus and the map still show: it acts only while the player controls the game.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HideHud(pub bool);

/// The layer of the game image while the interface is hidden: over every interface layer but
/// the toasts, which say how to show it again, and the tooltips and a dragged item, which show
/// only with a free pointer and so never while the player controls the game.
pub const VEIL: i32 = i32::MAX - 4;

/// Hides the interface, or shows it again, on [`HIDE_KEY`].
pub fn toggle_interface(keys: Res<ButtonInput<KeyCode>>, mut hidden: ResMut<HideHud>) {
    if keys.just_pressed(HIDE_KEY) {
        hidden.0 = !hidden.0;
    }
}

/// Draws the game image over every interface layer while the interface is hidden and the
/// player controls the game, and under them all otherwise.
fn veil(
    In(control): In<bool>,
    hidden: Res<HideHud>,
    mut views: Query<&mut GlobalZIndex, With<WorldView>>,
) {
    let wanted = match control && hidden.0 {
        true => GlobalZIndex(VEIL),
        false => GlobalZIndex(i32::MIN),
    };
    for mut layer in &mut views {
        layer.set_if_neq(wanted);
    }
}

/// Shows the interface again when the world is left, so the next one starts with it.
fn reveal(mut hidden: ResMut<HideHud>, mut views: Query<&mut GlobalZIndex, With<WorldView>>) {
    hidden.0 = false;
    for mut layer in &mut views {
        layer.set_if_neq(GlobalZIndex(i32::MIN));
    }
}

/// Registers the gameplay screen systems.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<HideHud>()
        .add_systems(OnEnter(Screen::Gameplay), enter)
        .add_systems(OnExit(Screen::Gameplay), reveal)
        .add_systems(
            Update,
            (
                toggle_interface.run_if(in_control),
                in_control.pipe(veil).run_if(in_state(Screen::Gameplay)),
                open_pause
                    .run_if(playing)
                    .run_if(not(crate::ui::typing))
                    .run_if(in_state(Computer::Closed))
                    .run_if(not(crate::fauna::guide::shown))
                    .run_if(not(crate::journey::shown))
                    .run_if(not(crate::craft::ui::shown))
                    .run_if(not(crate::craft::chest::shown))
                    .run_if(not(crate::menus::death::shown)),
                in_control
                    .pipe(crosshair_visibility)
                    .run_if(in_state(Screen::Gameplay)),
                restyle
                    .run_if(in_state(Screen::Gameplay))
                    .run_if(resource_exists_and_changed::<Persistent<Settings>>),
            ),
        );
}
