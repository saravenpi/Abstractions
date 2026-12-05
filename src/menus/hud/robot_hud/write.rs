//! Writing the state of the robot to the corner: which lines show, the fills, the words and their
//! tones. The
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
use crate::home::Bay;
use crate::screens::{Screen, in_control};
use crate::ui::theme;

/// Returns whether the node of `piece` shows for `view`, or nothing for a fill, and for the root
/// once the corner has nothing to say: its fade hides it.
pub(in crate::menus::hud) fn shows(view: &View, piece: Piece) -> Option<bool> {
    let hurt = view.hurt();
    Some(match piece {
        Piece::Root => return view.shown().then_some(true),
        Piece::Figure | Piece::HealthRow | Piece::HealthBar => hurt,
        Piece::Alarm => hurt && view.critical(),
        Piece::Cost(rank) => hurt && view.costly(rank).is_some(),
        Piece::ShieldRow => hurt && view.shield.is_some(),
        Piece::StaminaRow => view.stamina.is_some(),
        Piece::Armor => hurt && view.armor.is_some(),
        Piece::Part(_) | Piece::HealthFill | Piece::ShieldFill | Piece::StaminaFill => return None,
    })
}

/// Lays `node`, the node of `piece`, out for `view`.
fn lay(view: &View, piece: Piece, node: &mut Node) {
    let level = |share: f32| percent(share.clamp(0.0, 1.0) * 100.0);
    match piece {
        Piece::Part(part) => node.height = level(view.body.of(part)),
        Piece::HealthFill => node.width = level(view.health()),
        Piece::ShieldFill => node.width = level(view.shield.unwrap_or(0.0)),
        Piece::StaminaFill => node.width = level(view.stamina.unwrap_or(0.0)),
        _ => {
            if let Some(on) = shows(view, piece) {
                node.display = [Display::None, Display::Flex][usize::from(on)];
            }
        }
    }
}

/// Returns the colour of the fill of `piece` for `view`: a part and the health bar take the tone
/// of their health, the other meters stay `TEXT`.
fn colour(view: &View, piece: Piece) -> Option<Color> {
    match piece {
        Piece::Part(part) => Some(tone(view.body.of(part))),
        Piece::HealthFill => Some(tone(view.health())),
        _ => None,
    }
}

/// Returns the text of `words` for `view`, and its colour: the health in its tone, "Critical" in
/// the danger colour, the rest in `TEXT`.
fn write(view: &View, words: Words) -> (String, Color) {
    match words {
        Words::Health => (view.health_line(), tone(view.health())),
        Words::State => (view.state_line(), view.state_tone()),
        Words::Cost(rank) => (view.cost_line(rank), theme::TEXT),
        Words::Shield => (view.shield_line().to_string(), theme::TEXT),
        Words::Stamina => (view.stamina_line().to_string(), theme::TEXT),
        Words::Armor => (view.armor_line(), theme::TEXT),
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

/// The condition of the robot, its shield, its pack, its stamina and the repair station.
type Readings<'w> = (
    Res<'w, Condition>,
    Option<Res<'w, Shield>>,
    Option<Res<'w, Pack>>,
    Option<Res<'w, Stamina>>,
    Option<Res<'w, Bay>>,
);

/// Writes the state of the robot to the corner: what shows, the fills and the lines. With nothing
/// to say it only quiets the root and leaves the rest as it was, to fade out whole.
fn update(
    (condition, shield, pack, stamina, bay): Readings,
    mut pieces: Pieces,
    mut lines: Query<(&Words, &mut Text, &mut TextColor)>,
) {
    let shield = shield.as_deref().copied().unwrap_or_default();
    let rested = stamina.as_deref().copied().unwrap_or_default();
    let mending = bay.is_some_and(|bay| bay.working);
    let view = View::read(&condition, shield, pack.as_deref())
        .with_stamina(&rested)
        .with_mending(mending);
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
        if let (Some(tint), Some(mut fill)) = (colour(&view, *piece), fill) {
            fill.set_if_neq(BackgroundColor(tint));
        }
    }
    for (words, mut line, mut ink) in &mut lines {
        let (now, tint) = write(&view, *words);
        line.set_if_neq(Text(now));
        ink.set_if_neq(TextColor(tint));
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

/// Registers the corner: written when the body, the shield, the pack, the stamina or the repair
/// station change, and laid out as nothing once its fade is over.
pub(in crate::menus::hud) fn plugin(app: &mut App) {
    let dirty = resource_changed::<Condition>
        .or_else(resource_exists_and_changed::<Shield>)
        .or_else(resource_exists_and_changed::<Pack>)
        .or_else(resource_exists_and_changed::<Stamina>)
        .or_else(resource_exists_and_changed::<Bay>)
        .or_else(fresh);
    app.add_plugins(super::mend::plugin)
        .init_resource::<Condition>()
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
