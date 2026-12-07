//! The names the pack screen gives what the pack holds: the name of a stack, with the species of
//! a tissue, and its signature, the grade and the treatments of a tissue or what kind of thing it
//! is.

use crate::craft::matter::{Grade, Stuff, Treatment};
use crate::craft::pack::called;
use crate::life::Life;

/// Returns the name of a treatment as the pack shows it.
fn treated(treatment: Treatment) -> &'static str {
    match treatment {
        Treatment::SunDry => "sun-dried",
        Treatment::FireHarden => "fire-hardened",
        Treatment::FreezeSet => "freeze-set",
    }
}

/// Returns the name of a stack of `stuff`: the species and the class of a tissue from the planet
/// of `life`, else the class or the stone.
pub(super) fn stuff_name(stuff: &Stuff, life: Option<(&Life, u64)>) -> String {
    let kind = called(stuff);
    let Stuff::Tissue {
        planet, species, ..
    } = *stuff
    else {
        return kind.to_string();
    };
    let named = life.filter(|(_, seed)| *seed == planet);
    let species = named.and_then(|(life, _)| life.species.get(usize::from(species)));
    species.map_or_else(|| kind.to_string(), |s| format!("{} {kind}", s.name))
}

/// Returns the signature of a stack: the grade and treatments of a tissue, or category label.
pub(super) fn stack_signature(stuff: &Stuff) -> String {
    let Stuff::Tissue {
        grade, treated: t, ..
    } = stuff
    else {
        return match stuff {
            Stuff::Wood(_) => "wood".to_string(),
            Stuff::Charge(_) => "propellant".to_string(),
            Stuff::Bullet(_) | Stuff::Round(..) => "ammunition".to_string(),
            Stuff::Placeable(_) => "placeable".to_string(),
            Stuff::Backpack(_) => "backpack".to_string(),
            Stuff::Fitting(_) => "ship fitting".to_string(),
            Stuff::Glowcap => "fungus".to_string(),
            Stuff::Device(_) => "device".to_string(),
            Stuff::Mineral(_) => "stone".to_string(),
            Stuff::Tissue { .. } => unreachable!(),
        };
    };
    let grade = match grade {
        Grade::Clean => "clean",
        Grade::Good => "good",
        Grade::Poor => "poor",
    };
    let done = Treatment::ALL
        .into_iter()
        .filter(|x| t.0 & 1 << *x as u8 != 0);
    std::iter::once(grade)
        .chain(done.map(treated))
        .collect::<Vec<_>>()
        .join(", ")
}
