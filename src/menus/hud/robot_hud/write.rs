//! Writing the state of the robot to the corner: which lines show, the fills and the words. The
//! corner fades in and out through its gate over `motion::FADE` and keeps what it showed while it
//! fades out; once gone it is laid out as nothing, so the instruments above it come down. Spent
//! stamina alone shows the stamina meter alone, not the figure.

use bevy::prelude::*;

use super::super::Step;
use super::super::fade::{Gate, Quiet};
use super::super::frame::{View, tone};
use super::{Piece, Words};
use crate::condition::{Condition, Shield, Stamina};
use crate::craft::Pack;
use crate::screens::{Screen, in_control};

/// Returns whether the node of `piece` shows for `view`, or nothing for a fill, and for the root
/// once the corner has nothing to say: its fade hides it.
pub(in crate::menus::hud) fn shows(view: &View, piece: Piece) -> Option<bool> {
    let hurt = view.hurt();
    Some(match piece {
        Piece::Root => return view.shown().then_some(true),
        Piece::Figure => hurt,
        Piece::ShieldRow => hurt && view.shield.is_some(),
        Piece::StaminaRow => view.stamina.is_some(),
        Piece::WorstRow => view.named(),
        Piece::Alarm => view.alarm(),
        Piece::Armor => hurt && view.armor.is_some(),
        Piece::Part(_) | Piece::ShieldFill | Piece::StaminaFill => return None,
    })
}

/// Lays `node`, the node of `piece`, out for `view`.
fn lay(view: &View, piece: Piece, node: &mut Node) {
    let level = |share: f32| percent(share.clamp(0.0, 1.0) * 100.0);
    match piece {
        Piece::Part(part) => node.height = level(view.body.of(part)),
        Piece::ShieldFill => node.width = level(view.shield.unwrap_or(0.0)),
        Piece::StaminaFill => node.width = level(view.stamina.unwrap_or(0.0)),
        _ => {
            if let Some(on) = shows(view, piece) {
                node.display = [Display::None, Display::Flex][usize::from(on)];
            }
        }
    }
}

/// The nodes of the corner, with the colour of a fill and the quiet of the root.
type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Piece,
        &'static mut Node,
        Option<&'static mut BackgroundColor>,
        Option<&'static mut Quiet>,
    ),
>;

/// The condition of the robot, its shield, its pack and its stamina.
type Readings<'w> = (
    Res<'w, Condition>,
    Option<Res<'w, Shield>>,
    Option<Res<'w, Pack>>,
    Option<Res<'w, Stamina>>,
);

/// Writes the state of the robot to the corner: what shows, the fills and the lines. With nothing
/// to say it only quiets the root and leaves the rest as it was, to fade out whole.
fn update(
    (condition, shield, pack, stamina): Readings,
    mut pieces: Pieces,
    mut lines: Query<(&Words, &mut Text)>,
) {
    let shield = shield.as_deref().copied().unwrap_or_default();
    let rested = stamina.as_deref().copied().unwrap_or_default();
    let view = View::read(&condition, shield, pack.as_deref()).with_stamina(&rested);
    for (piece, mut node, fill, quiet) in &mut pieces {
        if let Some(mut quiet) = quiet {
            quiet.set_if_neq(Quiet(!view.shown()));
        }
        if !view.shown() {
            continue;
        }
        let mut next = node.clone();
        lay(&view, *piece, &mut next);
        node.set_if_neq(next);
        if let (Piece::Part(part), Some(mut fill)) = (piece, fill) {
            fill.set_if_neq(BackgroundColor(tone(view.body.of(*part))));
        }
    }
    for (words, mut line) in &mut lines {
        let now = match words {
            Words::Worst => view.worst_line(),
            Words::Shield => view.shield_line().to_string(),
            Words::Stamina => view.stamina_line().to_string(),
            Words::Armor => view.armor_line(),
        };
        line.set_if_neq(Text(now));
    }
}

/// Lays the corner out as nothing once it has faded out with nothing to say.
fn settle(mut roots: Query<(&Gate, &Quiet, &mut Node), With<Piece>>) {
    for (gate, quiet, mut node) in &mut roots {
        if quiet.0 && gate.alpha <= 0.0 && node.display != Display::None {
            node.display = Display::None;
        }
    }
}

/// Run condition: the corner was just spawned and needs its first state.
fn fresh(pieces: Query<(), Added<Piece>>) -> bool {
    !pieces.is_empty()
}

/// Registers the corner: written when the body, the shield, the pack or the stamina change, and
/// laid out as nothing once its fade is over.
pub(in crate::menus::hud) fn plugin(app: &mut App) {
    let dirty = resource_changed::<Condition>
        .or_else(resource_exists_and_changed::<Shield>)
        .or_else(resource_exists_and_changed::<Pack>)
        .or_else(resource_exists_and_changed::<Stamina>)
        .or_else(fresh);
    app.init_resource::<Condition>()
        .init_resource::<Shield>()
        .add_systems(
            Update,
            (
                update.run_if(dirty).before(Step::Fade),
                settle
                    .run_if(any_match_filter::<(With<Piece>, Changed<Gate>)>)
                    .after(Step::Fade),
            )
                .run_if(in_control)
                .run_if(in_state(Screen::Gameplay)),
        );
}
