//! The systems of the death sequence: the fall noticed, the sequence aged and drawn, the press
//! that respawns, and the black veil that clears.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Activate;

use super::cause::LastBlow;
use super::fallen::{Fallen, Rising};
use super::panel::{Again, Layer, cover, page, veil_fill};
use super::tune::VEIL_OUT;
use crate::condition::{Condition, Respawn};
use crate::craft::Pack;
use crate::home::Base;
use crate::net::{Session, offline};
use crate::player::Player;
use crate::space::{Anchor, Frame};
use crate::ui::theme;

/// Where the robot is and the base it would wake at.
type Where<'w, 's> = (
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Base>>,
    Query<'w, 's, &'static Transform, With<Player>>,
);

/// Returns the metres from the centre of `base` to the robot at `body`, when it is on the
/// planet of the base.
fn from_base(
    anchor: Option<&Anchor>,
    base: Option<&Base>,
    body: Option<&Transform>,
) -> Option<f64> {
    let anchor = anchor?;
    let base = base.filter(|base| anchor.frame == Frame::Surface(base.body))?;
    let at = anchor.to_frame(body?.translation);
    Some((at - base.centre).length())
}

/// Starts the sequence once the robot is destroyed: why, where, whether it left gear behind (only
/// on a planet, where the fall makes a cache), and the dark veil that comes over the world.
pub fn begin(
    mut commands: Commands,
    (last, pack): (Res<LastBlow>, Option<Res<Pack>>),
    (anchor, base, player): Where,
) {
    let metres = from_base(anchor.as_deref(), base.as_deref(), player.single().ok());
    let grounded = anchor.is_some_and(|anchor| matches!(anchor.frame, Frame::Surface(_)));
    let carried = grounded && player.single().is_ok() && pack.is_some_and(|pack| !pack.bare());
    commands.insert_resource(Fallen::new(last.0.clone(), metres, carried));
    commands.spawn(cover(Layer::Veil, Color::NONE));
}

/// Ages the sequence by real time and sets the pace of the world: slow alone, never in a session.
pub fn age(
    real: Res<Time<Real>>,
    session: Option<Res<Session>>,
    mut fallen: ResMut<Fallen>,
    mut world: ResMut<Time<Virtual>>,
) {
    fallen.since += real.delta_secs();
    let pace = fallen.pace(offline(session));
    if world.relative_speed() != pace {
        world.set_relative_speed(pace);
    }
}

/// Draws the sequence: the dark veil as far as it has come, the panel once it is due, and the
/// respawn button live once it is ready.
pub fn draw(
    mut commands: Commands,
    fallen: Res<Fallen>,
    mut layers: Query<(&Layer, &mut BackgroundColor)>,
    waiting: Query<Entity, (With<Again>, With<InteractionDisabled>)>,
) {
    let mut paged = false;
    for (layer, mut fill) in &mut layers {
        paged |= *layer == Layer::Page;
        if *layer == Layer::Veil {
            fill.set_if_neq(BackgroundColor(veil_fill(&fallen)));
        }
    }
    if fallen.panel() && !paged {
        commands.spawn(page(&fallen));
    }
    for button in waiting.iter().filter(|_| fallen.ready()) {
        commands.entity(button).remove::<InteractionDisabled>();
    }
}

/// Respawns the robot when the ready button is pressed: the fall takes it from there, the world
/// runs at its pace again, and a black veil clears over the base.
pub fn press(
    event: On<Activate>,
    (buttons, fallen): (Query<(), With<Again>>, Option<Res<Fallen>>),
    (layers, mut world): (Query<Entity, With<Layer>>, ResMut<Time<Virtual>>),
    mut respawn: MessageWriter<Respawn>,
    mut commands: Commands,
) {
    let ready = fallen.is_some_and(|fallen| fallen.ready());
    if !buttons.contains(event.entity) || !ready {
        return;
    }
    respawn.write(Respawn);
    world.set_relative_speed(1.0);
    for layer in &layers {
        commands.entity(layer).despawn();
    }
    commands.remove_resource::<Fallen>();
    commands.insert_resource(Rising::default());
    commands.spawn(cover(Layer::Black, theme::BACKGROUND));
}

/// Clears the black veil after the respawn, then ends the sequence.
pub fn rise(
    mut commands: Commands,
    real: Res<Time<Real>>,
    mut rising: ResMut<Rising>,
    mut layers: Query<(Entity, &Layer, &mut BackgroundColor)>,
) {
    rising.since += real.delta_secs();
    let left = 1.0 - (rising.since / VEIL_OUT).clamp(0.0, 1.0);
    for (entity, layer, mut fill) in &mut layers {
        match (*layer, left > 0.0) {
            (Layer::Black, true) => {
                fill.set_if_neq(BackgroundColor(theme::BACKGROUND.with_alpha(left)));
            }
            (Layer::Black, false) => commands.entity(entity).despawn(),
            _ => {}
        }
    }
    if left <= 0.0 {
        commands.remove_resource::<Rising>();
    }
}

/// Ends the sequence when the world closes, and gives the world its pace back.
pub fn leave(mut commands: Commands, mut world: ResMut<Time<Virtual>>) {
    commands.remove_resource::<Fallen>();
    commands.remove_resource::<Rising>();
    world.set_relative_speed(1.0);
}

/// Run condition: the robot is destroyed and no sequence runs for it yet, nor clears after one.
pub fn struck(
    condition: Res<Condition>,
    fallen: Option<Res<Fallen>>,
    rising: Option<Res<Rising>>,
) -> bool {
    condition.ruined() && fallen.is_none() && rising.is_none()
}
