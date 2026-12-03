//! Mending in the field: a plate is patched with something hard, a joint is bound with sinew or
//! resin. The robot spends what it carries, and no patch lifts a part past [`PATCH_CAP`].

use bevy::prelude::*;

use super::tune::{BIND_MASS, HARD, PATCH, PATCH_CAP, PLATE_MASS};
use crate::condition::{Condition, Part};
use crate::craft::matter::{Class, Stuff};
use crate::craft::pack::{Pack, Stack};
use crate::player::{Interact, Verb};
use crate::settings::{Persistent, Settings};
use crate::ui::{Icon, Toast};

/// Returns true when `stack` binds a joint: sinew or resin.
fn binds(stack: &Stack) -> bool {
    matches!(
        stack.stuff,
        Stuff::Tissue {
            class: Class::Hide | Class::Resin,
            ..
        }
    )
}

/// Returns true when `stack` patches a plate: a hard stone or a hard part of an animal, never a
/// bullet, a round or powder, which are ammunition.
fn patches(stack: &Stack) -> bool {
    matches!(stack.stuff, Stuff::Mineral(_) | Stuff::Tissue { .. })
        && stack.material.hardness >= HARD
}

/// Returns the heap of `pack` that mends a part, and the mass it takes: the strongest binding for a
/// joint, the softest hard material for a plate, so the best stays for tools.
pub fn supply(pack: &Pack, joint: bool) -> Option<(Stuff, f32)> {
    let (mass, mut heaps): (f32, Vec<&Stack>) = match joint {
        true => (BIND_MASS, pack.stacks.iter().filter(|s| binds(s)).collect()),
        false => (
            PLATE_MASS,
            pack.stacks.iter().filter(|s| patches(s)).collect(),
        ),
    };
    heaps.retain(|heap| heap.mass >= mass);
    let key = |heap: &&Stack| match joint {
        true => -heap.material.strength,
        false => heap.material.hardness,
    };
    heaps
        .into_iter()
        .min_by(|a, b| key(a).total_cmp(&key(b)))
        .map(|heap| (heap.stuff, mass))
}

/// Returns the part a patch would mend now, with the heap it takes and its mass: the worst part
/// under [`PATCH_CAP`] that `pack` can supply.
pub fn worst(condition: &Condition, pack: &Pack) -> Option<(Part, Stuff, f32)> {
    condition
        .damaged()
        .into_iter()
        .filter(|part| condition.of(*part) < PATCH_CAP)
        .find_map(|part| supply(pack, part.joint()).map(|(stuff, mass)| (part, stuff, mass)))
}

/// Mends the worst part the pack can supply and returns it: a patch costs [`PLATE_MASS`] or
/// [`BIND_MASS`] of material and gives back [`PATCH`] of health up to [`PATCH_CAP`].
pub fn patch(condition: &mut Condition, pack: &mut Pack) -> Option<Part> {
    let (part, stuff, mass) = worst(condition, pack)?;
    pack.take(&stuff, mass).then_some(())?;
    condition.mend(part, PATCH, PATCH_CAP);
    Some(part)
}

/// Returns why a patch mends nothing on `condition`, as the title and the line of a toast: every
/// part is whole, a patch reaches no further, or the pack holds nothing to mend with.
pub fn refusal(condition: &Condition) -> (&'static str, &'static str) {
    let hurt = condition.damaged();
    let patchable = hurt.iter().any(|part| condition.of(*part) < PATCH_CAP);
    match (hurt.is_empty(), patchable) {
        (true, _) => ("Nothing to mend", "Every part is whole."),
        (false, false) => (
            "A patch reaches no further",
            "The repair station at home mends the rest.",
        ),
        (false, true) => (
            "Nothing to mend with",
            "A plate takes hard stone, a joint hide or resin.",
        ),
    }
}

/// Offers to patch the worst part of the robot while the pack can supply it, and patches it when the
/// mend key is pressed; pressed with nothing to patch, a toast says why. The part is looked for
/// again only when the robot or the pack changed.
pub fn press(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (mut condition, mut pack): (ResMut<Condition>, ResMut<Pack>),
    (mut interact, mut toasts): (ResMut<Interact>, Option<MessageWriter<Toast>>),
    mut found: Local<Option<Part>>,
) {
    if condition.is_changed() || pack.is_changed() {
        *found = worst(&condition, &pack).map(|(part, ..)| part);
    }
    let Some(part) = *found else {
        if keys.just_pressed(settings.controls.keys.mend)
            && let Some(toasts) = toasts.as_mut()
        {
            let (title, why) = refusal(&condition);
            toasts.write(Toast::note(Icon::Repair, title).with_detail(why));
        }
        return;
    };
    interact.offer(Verb::Mend, part.name());
    if keys.just_pressed(settings.controls.keys.mend) {
        patch(&mut condition, &mut pack);
    }
}
