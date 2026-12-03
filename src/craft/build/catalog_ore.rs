//! The ore a recipe takes: an any-mineral input takes the whole count of one mineral, the ore
//! chosen in the workshop when it is allowed and the pack holds it, else the first allowed one the
//! pack holds. The input whose mineral the item is made of is named here, so the preview and the
//! craft agree on what the item is.

use super::catalog::{Blueprint, BlueprintOutput, IngredientNeed};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::Pack;

/// Returns the one mineral of `allowed` an input takes from `pack`: `chosen` when it is allowed and
/// the pack holds it, else the first of `allowed` the pack holds, or nothing when it holds none.
pub fn picked(allowed: &[Mineral], pack: &Pack, chosen: Mineral) -> Option<Mineral> {
    let held = |m: &Mineral| pack.count_of(&Stuff::Mineral(*m)) > 0;
    let own = Some(chosen).filter(|m| allowed.contains(m) && held(m));
    own.or_else(|| allowed.iter().copied().find(held))
}

/// Returns the mineral an input of `allowed` shows: the one it takes, else `chosen` when it is
/// allowed, else the first allowed.
pub(super) fn shown(allowed: &[Mineral], pack: &Pack, chosen: Mineral) -> Mineral {
    let fallback = if allowed.contains(&chosen) {
        chosen
    } else {
        allowed.first().copied().unwrap_or(chosen)
    };
    picked(allowed, pack, chosen).unwrap_or(fallback)
}

/// Returns the place of the input of `bp` whose mineral the item is made of: the plates of an
/// armor piece, the barrel of a gun, the head of a hand weapon or a pickaxe; nothing for a stack.
pub fn material_input(bp: &Blueprint) -> Option<usize> {
    match bp.output {
        BlueprintOutput::Armor { .. } => Some(0),
        BlueprintOutput::Firearm(_) | BlueprintOutput::Melee(_) => Some(1),
        BlueprintOutput::Stack { .. } | BlueprintOutput::ChosenBullet(_) => None,
    }
}

/// Returns the mineral the item of `bp` is made of from `pack` with `chosen` picked, as the
/// workshop previews it and the craft makes it: ironstone, the stand-in the craft records, when the
/// input is not a mineral, as the hide of a bow, and `chosen` for a recipe of no material input.
pub fn made_of(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> Mineral {
    let input = material_input(bp).and_then(|at| bp.inputs.get(at));
    match input.map(|input| input.need) {
        Some(IngredientNeed::AnyMineral { allowed, .. }) => shown(allowed, pack, chosen),
        Some(IngredientNeed::Exact(Stuff::Mineral(mineral))) => mineral,
        Some(_) => Mineral::Ironstone,
        None => chosen,
    }
}
