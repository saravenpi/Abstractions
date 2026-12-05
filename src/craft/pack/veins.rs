//! The first find of each mineral: the first time the pack gains a mineral that takes a pickaxe to
//! break, in a world, a toast names it. The book of the pack remembers which were told, so it
//! is said once per world and survives a fall. A mineral the pack gains while the player does not
//! control the robot, as a world loads or from a chest, is noted without a word, and so is what a
//! world from before the recipe book already held.

use bevy::prelude::*;

use super::Pack;
use super::tier::mineral_tier;
use super::words::mineral_name;
use crate::craft::matter::{Mineral, Stuff};
use crate::screens::in_control;
use crate::ui::{Icon, Toast, Weight};

/// Returns the minerals `pack` holds that take a pickaxe to break and that its book has not
/// noted yet.
pub fn fresh(pack: &Pack) -> Vec<Mineral> {
    let new = |mineral: &Mineral| {
        mineral_tier(*mineral) > 0
            && !pack.book.veins.contains(mineral)
            && pack.count_of(&Stuff::Mineral(*mineral)) > 0
    };
    Mineral::ALL.iter().copied().filter(new).collect()
}

/// Returns the toast for the first find of `mineral`: good news, named for it. It does not say
/// vein, since the stone may come off a rock or from what an animal left, and it is not rare: the
/// achievement of the first ore is the rare one.
pub fn struck(mineral: Mineral) -> Toast {
    let title = format!("First {}", mineral_name(mineral));
    Toast::note(Icon::Crystal, title)
        .with_detail("A stone only a pickaxe breaks")
        .weighing(Weight::Good)
}

/// Notes every pick-gated mineral the pack holds for the first time, and tells each one when the
/// player controls the robot, `control`: then it was dug out or picked up.
fn veins(In(control): In<bool>, mut pack: ResMut<Pack>, mut toasts: Option<MessageWriter<Toast>>) {
    let new = fresh(&pack);
    if new.is_empty() || !pack.kitted {
        return;
    }
    if let Some(toasts) = toasts.as_mut().filter(|_| control && pack.book.opened) {
        toasts.write_batch(new.iter().copied().map(struck));
    }
    pack.book.veins.extend(new);
}

/// Registers the first veins, read on every change of the pack, after the pack of a world is
/// read and before the book is first filled from it.
pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        in_control
            .pipe(veins)
            .after(super::load)
            .before(crate::craft::build::book::learn)
            .run_if(resource_changed::<Pack>),
    );
}
