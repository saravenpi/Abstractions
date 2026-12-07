//! Affordability queries, Have/Need counts, and batch crafting execution for [`Blueprint`]s.
//!
//! An any-mineral input takes the whole count of one mineral, never a mix: the ore chosen in the
//! workshop when it is allowed and the pack holds it, else the first allowed one the pack holds, the
//! most common first. The checklist, the preview and the craft all read
//! [`super::catalog_ore::picked`], so the item the workshop shows is the item it makes, and a rare
//! stone is spent only when the player picks it.

use super::catalog::{Blueprint, BlueprintOutput, IngredientNeed, output_material};
use super::catalog_ore::{material_input, picked, shown};
use crate::craft::gun::Gun;
use crate::craft::matter::{ChargeKind, Class, Grade, Mineral, Stuff, Treatments};
use crate::craft::pack::{Pack, SlotEntry};

/// Returns every stack of a part of one of `classes` carried in `pack`, from any animal: its stuff
/// and how many units it holds.
fn parts(pack: &Pack, classes: &[Class]) -> Vec<(Stuff, u16)> {
    let part = |entry: &SlotEntry| match *entry {
        SlotEntry::Stack {
            stuff: stuff @ Stuff::Tissue { class, .. },
            count,
            ..
        } => classes.contains(&class).then_some((stuff, count)),
        _ => None,
    };
    pack.grid.iter().flatten().filter_map(part).collect()
}

/// Returns a part of `class` of no animal, which stands for the ingredient while the pack carries
/// none.
fn no_part(class: Class) -> Stuff {
    Stuff::Tissue {
        planet: 0,
        species: 0,
        tissue: 0,
        class,
        grade: Grade::Good,
        treated: Treatments::default(),
    }
}

/// Takes `want` units of parts of `classes` out of `pack`, from any animal, and returns whether it
/// held enough.
fn take_parts(pack: &mut Pack, classes: &[Class], want: u16) -> bool {
    let mut rem = want;
    for (stuff, count) in parts(pack, classes) {
        let take = count.min(rem);
        if take > 0 && pack.take_count(&stuff, take) {
            rem -= take;
        }
    }
    rem == 0
}

/// Returns total units held in `pack` satisfying `need` (using `chosen` for bullet slug mineral):
/// for an any-mineral input, the units of the one mineral it takes.
pub fn ingredient_have(pack: &Pack, need: &IngredientNeed, chosen: Mineral) -> u32 {
    match *need {
        IngredientNeed::Exact(stuff) => pack.count_of(&stuff),
        IngredientNeed::ChosenMineral => pack.count_of(&Stuff::Mineral(chosen)),
        IngredientNeed::AnyCharge => {
            pack.count_of(&Stuff::Charge(ChargeKind::SparkPowder))
                + pack.count_of(&Stuff::Charge(ChargeKind::BrimstonePowder))
        }
        IngredientNeed::AnyMineral { allowed, .. } => {
            pack.count_of(&Stuff::Mineral(shown(allowed, pack, chosen)))
        }
        IngredientNeed::AnyHide => parts(pack, &[Class::Hide])
            .iter()
            .map(|(_, n)| u32::from(*n))
            .sum(),
        IngredientNeed::AnyPart { classes, .. } => parts(pack, classes)
            .iter()
            .map(|(_, n)| u32::from(*n))
            .sum(),
    }
}

/// Returns display label and sample [`Stuff`] for an ingredient slot.
pub fn ingredient_sample(need: &IngredientNeed, pack: &Pack, chosen: Mineral) -> (String, Stuff) {
    match *need {
        IngredientNeed::Exact(s) => (crate::craft::pack::called(&s).to_string(), s),
        IngredientNeed::ChosenMineral => (
            crate::craft::pack::called(&Stuff::Mineral(chosen)).to_string(),
            Stuff::Mineral(chosen),
        ),
        IngredientNeed::AnyCharge => {
            let spark = pack.count_of(&Stuff::Charge(ChargeKind::SparkPowder));
            let s = if spark > 0 {
                Stuff::Charge(ChargeKind::SparkPowder)
            } else {
                Stuff::Charge(ChargeKind::BrimstonePowder)
            };
            ("powder (Spark / Brimstone)".to_string(), s)
        }
        IngredientNeed::AnyMineral { label, allowed, .. } => (
            label.to_string(),
            Stuff::Mineral(shown(allowed, pack, chosen)),
        ),
        IngredientNeed::AnyHide => {
            let carried = parts(pack, &[Class::Hide]).first().map(|(stuff, _)| *stuff);
            (
                "hide (any animal)".to_string(),
                carried.unwrap_or(no_part(Class::Hide)),
            )
        }
        IngredientNeed::AnyPart { label, classes, .. } => {
            let carried = parts(pack, classes).first().map(|(stuff, _)| *stuff);
            (label.to_string(), carried.unwrap_or(no_part(classes[0])))
        }
    }
}

/// Consumes `want` units from `pack` for `need` and returns the mineral used, the one
/// [`super::catalog_ore::picked`] names for an any-mineral input.
fn consume_need(
    pack: &mut Pack,
    need: &IngredientNeed,
    want: u16,
    chosen: Mineral,
) -> Option<Mineral> {
    match *need {
        IngredientNeed::Exact(s) => pack.take_count(&s, want).then_some(match s {
            Stuff::Mineral(m) => m,
            _ => Mineral::Ironstone,
        }),
        IngredientNeed::ChosenMineral => pack
            .take_count(&Stuff::Mineral(chosen), want)
            .then_some(chosen),
        IngredientNeed::AnyCharge => {
            let mut rem = want;
            for c in [ChargeKind::SparkPowder, ChargeKind::BrimstonePowder] {
                let s = Stuff::Charge(c);
                let avail = pack.count_of(&s).min(u32::from(rem)) as u16;
                if avail > 0 && pack.take_count(&s, avail) {
                    rem -= avail;
                }
            }
            (rem == 0).then_some(Mineral::Brimstone)
        }
        IngredientNeed::AnyMineral { allowed, .. } => {
            let mineral = picked(allowed, pack, chosen)?;
            pack.take_count(&Stuff::Mineral(mineral), want)
                .then_some(mineral)
        }
        IngredientNeed::AnyHide => {
            take_parts(pack, &[Class::Hide], want).then_some(Mineral::Ironstone)
        }
        IngredientNeed::AnyPart { classes, .. } => {
            take_parts(pack, classes, want).then_some(Mineral::Ironstone)
        }
    }
}

/// Returns how many batches of `bp` can currently be crafted given ingredients in `pack`.
pub fn max_craftable(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> u16 {
    let from_inputs = bp
        .inputs
        .iter()
        .map(|i| ingredient_have(pack, &i.need, chosen) / u32::from(i.count.max(1)))
        .min()
        .unwrap_or(0);
    from_inputs.min(99) as u16
}

/// Crafts `times` batches of `bp` inside `pack`, returning status notice or reason on failure. A
/// fitting of the ship takes its ingredients and goes nowhere in the pack: the caller builds it
/// into the hold, see [`crate::craft::chest::fit_in`].
pub fn craft_blueprint(
    bp: &Blueprint,
    pack: &mut Pack,
    chosen: Mineral,
    times: u16,
) -> Result<String, &'static str> {
    let n = times.clamp(1, max_craftable(bp, pack, chosen).max(1));
    if max_craftable(bp, pack, chosen) < n {
        return Err("Missing ingredients for this recipe.");
    }
    let mut staged = pack.clone();
    let mut made = Mineral::Ironstone;
    for (idx, ing) in bp.inputs.iter().enumerate() {
        let total = ing.count.saturating_mul(n);
        let used = consume_need(&mut staged, &ing.need, total, chosen)
            .ok_or("Missing ingredients for this recipe.")?;
        if Some(idx) == material_input(bp) {
            made = used;
        }
    }
    match bp.output {
        BlueprintOutput::Stack {
            stuff: Stuff::Fitting(_),
            count,
        } => {
            *pack = staged;
            Ok(format!("Built {} {}.", count.saturating_mul(n), bp.name))
        }
        BlueprintOutput::Stack { stuff, count } => {
            let total = count.saturating_mul(n);
            if staged.room_for(&stuff) < u32::from(total) {
                return Err("Pack full: no free stack room for output.");
            }
            staged.add_stack(stuff, output_material(&stuff), total);
            *pack = staged;
            Ok(format!("Made {} {}.", total, bp.name))
        }
        BlueprintOutput::ChosenBullet(count) => {
            let stuff = Stuff::Bullet(chosen);
            let total = count.saturating_mul(n);
            if staged.room_for(&stuff) < u32::from(total) {
                return Err("Pack full: no free stack room for bullets.");
            }
            staged.add_stack(stuff, output_material(&stuff), total);
            *pack = staged;
            Ok(format!(
                "Made {} {}.",
                total,
                crate::craft::pack::called(&stuff)
            ))
        }
        BlueprintOutput::Firearm(kind) => {
            for _ in 0..n {
                let slot = staged
                    .grid
                    .iter()
                    .position(Option::is_none)
                    .ok_or("Pack full: free a slot for the firearm.")?;
                let id = staged.next;
                staged.next = staged.next.wrapping_add(1);
                staged.guns.push(Gun::new(id, kind, made));
                staged.grid[slot] = Some(SlotEntry::Gun(id));
                staged.sync_views();
            }
            *pack = staged;
            Ok(format!("Made {} {}.", n, bp.name))
        }
        BlueprintOutput::Melee(figure) => {
            crate::craft::arms::make(&mut staged, figure, made, n)?;
            *pack = staged;
            Ok(format!("Made {} {}.", n, bp.name))
        }
        BlueprintOutput::Armor { slot, shielded } => {
            for _ in 0..n {
                staged
                    .add_armor(slot, made, shielded)
                    .ok_or("Pack full: free a slot for the armour.")?;
            }
            *pack = staged;
            Ok(format!("Made {} {}.", n, bp.name))
        }
    }
}
