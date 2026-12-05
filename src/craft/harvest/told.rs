//! What a cut tells the player: the tissue the pack gained with its grade, and a warning when the
//! pack could not take all of it, so the rest is laid on the ground and not lost.

use crate::craft::matter::{Grade, Stuff};
use crate::craft::pack::tune::CRUMB;
use crate::craft::pack::{Pack, Stack, called};
use crate::ui::{Icon, Toast, Weight};

/// Mass under which a gain is told in grams, in kilograms.
const GRAMS_UNDER: f32 = 0.1;

/// Returns the words for the `grade` of a harvested tissue.
fn graded(grade: Grade) -> &'static str {
    match grade {
        Grade::Clean => "Clean grade",
        Grade::Good => "Good grade",
        Grade::Poor => "Poor grade",
    }
}

/// Returns the name of `stuff` with a capital first letter.
fn named(stuff: &Stuff) -> String {
    let name = called(stuff);
    let (first, rest) = name.split_at(name.len().min(1));
    format!("{}{rest}", first.to_ascii_uppercase())
}

/// Returns the toast for `kept` kilograms of `stack` cut into the pack, such as `Hide +0.8 kg`,
/// in grams under a tenth of a kilogram, with the grade of a tissue under it.
pub fn gained(stack: &Stack, kept: f32) -> Toast {
    let amount = match kept < GRAMS_UNDER {
        true => format!("{:.0} g", kept * 1.0e3),
        false => format!("{kept:.1} kg"),
    };
    let toast = Toast::note(Icon::Pack, format!("{} +{amount}", named(&stack.stuff)));
    match stack.stuff {
        Stuff::Tissue { grade, .. } => toast.with_detail(graded(grade)),
        _ => toast,
    }
}

/// Returns the toast for a cut the pack could not take whole: the rest of `stack` lies on the
/// ground when `laid`, and is lost where there is no ground to lay it on.
pub fn refused(stack: &Stack, laid: bool) -> Toast {
    let name = called(&stack.stuff);
    let detail = match laid {
        true => format!("The rest of the {name} lies on the ground"),
        false => format!("The rest of the {name} is lost"),
    };
    Toast::note(Icon::Pack, "Pack full")
        .with_detail(detail)
        .weighing(Weight::Warn)
}

/// Stows `stack` into `pack` within `room` kilograms and returns the mass kept and the part the
/// pack refused: at least one whole unit of it, or all of a stack that found no slot.
pub fn stowed(pack: &mut Pack, stack: Stack, room: f32) -> (f32, Option<Stack>) {
    let kept = pack.stow(stack, room);
    let over = stack.mass - kept;
    let unit = stack.stuff.unit_mass().max(CRUMB);
    let refused = over >= unit || (kept == 0.0 && over >= CRUMB);
    let rest = refused.then_some(Stack {
        mass: over,
        ..stack
    });
    (kept, rest)
}
