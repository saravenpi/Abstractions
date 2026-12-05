//! Toasts of the recipe book: the recipes just learnt, how far a pick-up got the tracked recipe,
//! and the moment the tracked recipe is ready to make.

use bevy::prelude::*;

use super::gain::split;
use crate::craft::Pack;
use crate::craft::build::Learnt;
use crate::craft::build::track::{gain, ready_words, tracked};
use crate::craft::matter::Mineral;
use crate::settings::{KeyLabels, Labels, Persistent, Settings};
use crate::ui::{Icon, Toast, Weight};

/// The ore the tracker reads an any-ore input with: the one the pack holds comes first anyway.
const CHOSEN: Mineral = Mineral::Basalt;

/// Returns the toast for the recipes called `names`, just learnt: "New recipe: Copper pickaxe",
/// or how many with their names, as something the player worked for. Nothing for none.
pub fn learnt_toast(names: &[&str]) -> Option<Toast> {
    let toast = match names {
        [] => return None,
        [one] => Toast::note(Icon::Workshop, format!("New recipe: {one}")),
        many => {
            let title = format!("{} new recipes", many.len());
            Toast::note(Icon::Workshop, title).with_detail(many.join(", "))
        }
    };
    Some(toast.weighing(Weight::Good))
}

/// Returns `toast` with how far it got the tracked recipe of `pack` as its detail, when it is
/// the gain of a stuff that recipe needs: "Copper +2" gains "3 of 3 for Copper pickaxe".
pub fn detailed(toast: Toast, pack: &Pack) -> Toast {
    let found = split(&toast.title).and_then(|got| gain(pack, got.name, CHOSEN));
    match found {
        Some(detail) => toast.with_detail(detail),
        None => toast,
    }
}

/// Returns the toast that says the tracked recipe of `pack` is ready, with `pack_key` named by
/// `labels` for a recipe made by hand.
pub fn ready_toast(pack: &Pack, labels: &KeyLabels, pack_key: KeyCode) -> Option<Toast> {
    let (title, detail) = ready_words(tracked(pack)?);
    let toast = Toast::note(Icon::Workshop, title).weighing(Weight::Good);
    Some(toast.with_detail(labels.fill(detail, &[pack_key])))
}

/// Tells each set of recipes just learnt.
pub fn learnt(mut learnt: MessageReader<Learnt>, mut toasts: MessageWriter<Toast>) {
    for Learnt(names) in learnt.read() {
        if let Some(toast) = learnt_toast(names) {
            toasts.write(toast);
        }
    }
}

/// Tells once that the tracked recipe is ready, the moment the pack first holds all it needs.
/// `was` keeps the recipe tracked and whether it was ready when the pack changed last.
pub fn ready(
    pack: Res<Pack>,
    (labels, settings): (Labels, Res<Persistent<Settings>>),
    mut was: Local<Option<(&'static str, bool)>>,
    mut toasts: MessageWriter<Toast>,
) {
    let now =
        tracked(&pack).map(|bp| (bp.id, crate::craft::build::track::ready(bp, &pack, CHOSEN)));
    let rose =
        matches!((*was, now), (Some((before, false)), Some((after, true))) if before == after);
    *was = now;
    let key = settings.controls.keys.pack;
    if let Some(toast) = ready_toast(&pack, &labels.get(), key).filter(|_| rose) {
        toasts.write(toast);
    }
}
