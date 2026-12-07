//! Breaking with the left mouse button held, as in Minecraft: aimed at a rock, a tree or the
//! ground, the robot strikes it blow after blow while the button stays down. Each blow that lands
//! cracks stone and ground, and the one that breaks it takes a piece off or digs; a tree is chopped.
//! The wind-up of each blow is its progress. With bare hands, a tool slung on the back, a pickaxe or
//! a hammer it breaks; an axe chops a tree. A drawn weapon or a held gun is offered nothing to
//! break, so the button swings or fires as before. A breaker or a blasting charge in the hand
//! takes the ground the button holds instead of a swing, see [`super::power`].

use bevy::prelude::*;

use super::aim::Aim;
use super::dig::reach;
use super::power::{Pointed, tooled};
use super::strike::{Below, named};
use super::tier::breaker;
use super::{Forage, HarvestTarget, Knock};
use crate::craft::Pack;
use crate::craft::build::Figure;
use crate::craft::wield::Held;
use crate::player::{Interact, PRIMARY, Squared, Verb};
use crate::world::rocks::Rock;

/// What the left mouse button breaks: a rock, or a tree or the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    /// A rock or a mineral node of a cave, broken a piece at a time.
    Rock(Rock),
    /// A tree to chop or ground to dig.
    Harvest(HarvestTarget),
}

/// Returns true when the left mouse button breaks rather than swings, the hotbar holding `held`,
/// drawn when `drawn`, a gun in the hand when `gun`, aimed at a tree when `tree`: bare hands, a
/// tool slung on the back, a pickaxe or a hammer break anything, an axe chops a tree, and any
/// other drawn tool, a weapon, swings. A gun fires.
pub fn breaks(held: &Held, (drawn, gun): (bool, bool), tree: bool) -> bool {
    if gun {
        return false;
    }
    let Some(hold) = held.0.as_ref().filter(|_| drawn) else {
        return true;
    };
    match Figure::of(hold.intent, &hold.build) {
        Figure::Pickaxe | Figure::Hammer => true,
        Figure::Axe => tree,
        _ => false,
    }
}

/// Returns what the crosshair rests on that the left button could break, and where.
fn marked(aim: &Aim) -> Option<(Mark, Vec3)> {
    let rock = aim.rock().filter(|(rock, _)| rock.stone().is_some());
    let tree = || aim.tree().map(|(tree, at)| (HarvestTarget::Tree(tree), at));
    let ground = || aim.ground().map(|at| (HarvestTarget::Ground, at));
    rock.map(|(rock, at)| (Mark::Rock(rock), at)).or_else(|| {
        tree()
            .or_else(ground)
            .map(|(what, at)| (Mark::Harvest(what), at))
    })
}

/// The hands: the tool of the hotbar, whether it is drawn, and the pack, which may hold a gun.
type Hands<'w> = (Res<'w, Held>, Option<Res<'w, Squared>>, Res<'w, Pack>);

/// Offers to break `mark` at `at`: the rock, the tree, or the ground, with what it is and how deep
/// it is dug, as `below` reads it for a dig of `held`.
fn offer(interact: &mut Interact, below: &Below, held: &Held, (mark, at): (Mark, Vec3)) {
    match mark {
        Mark::Rock(_) => interact.offer(Verb::Stone, "rock"),
        Mark::Harvest(HarvestTarget::Ground) => {
            let (thing, down) = named(at, below, reach(breaker(held)));
            interact.dug(Verb::Stone, thing, down)
        }
        Mark::Harvest(_) => interact.offer(Verb::Stone, "tree"),
    }
}

/// Offers to break the rock, the tree or the ground under the crosshair when the hands break it,
/// and, while the left mouse button is held on it, asks for a blow every frame: the swing paces
/// them, one at a time. Ground held with a breaker or a blasting charge in the hand is pointed out
/// to them instead.
pub(crate) fn gather(
    (buttons, aim): (Res<ButtonInput<MouseButton>>, Aim),
    (mut interact, below): (ResMut<Interact>, Below),
    (held, squared, pack): Hands,
    (mut knocks, mut forages): (MessageWriter<Knock>, MessageWriter<Forage>),
    mut pointed: ResMut<Pointed>,
) {
    pointed.0 = None;
    let drawn = squared.is_some_and(|squared| squared.drawn);
    let gun = pack.held_gun().is_some();
    let tree = |mark: &Mark| matches!(mark, Mark::Harvest(HarvestTarget::Tree(_)));
    let Some((mark, at)) = marked(&aim).filter(|(m, _)| breaks(&held, (drawn, gun), tree(m)))
    else {
        return;
    };
    offer(&mut interact, &below, &held, (mark, at));
    if !(interact.digs() && buttons.pressed(PRIMARY)) {
        return;
    }
    let target = match mark {
        Mark::Rock(rock) => {
            knocks.write(Knock { rock, at });
            return;
        }
        Mark::Harvest(HarvestTarget::Ground) if tooled(&pack) => {
            pointed.0 = Some(at);
            return;
        }
        Mark::Harvest(HarvestTarget::Ground) => HarvestTarget::Face,
        Mark::Harvest(target) => target,
    };
    forages.write(Forage { target, at });
}
