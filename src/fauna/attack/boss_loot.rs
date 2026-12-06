//! What the largest animal of a planet leaves on the ground when it dies.

use bevy::prelude::*;

use crate::craft::ground::{Note, Shed, Thing};
use crate::craft::matter::{
    ChargeKind, Class, Grade, Mineral, Stuff, Treatments, bullet_mass, material,
};
use crate::craft::pack::Stack;
use crate::fauna::guide::Seen;
use crate::life::Species;
use crate::life::body::PartKind;
use crate::world::Terrain;

/// Minerals every one of them leaves.
const APEX_TROPHIES: [Mineral; 5] = [
    Mineral::Wolframite,
    Mineral::Corundum,
    Mineral::Osmium,
    Mineral::Moissanite,
    Mineral::Lonsdaleite,
];

/// Sent when an animal of a [`Species::boss`] species dies, so what it leaves is dropped.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct BossSlain {
    /// Index of its species in the planet's life.
    pub species: u16,
    /// Name of its kind.
    pub name: String,
    /// Terrain seed of the planet.
    pub planet: u64,
    /// True on the machine that killed it, which drops what it leaves. The others only tell the kill,
    /// so a kill in a session drops its loot once.
    pub loot: bool,
}

/// Builds the boosted [`Thing::Heap`] tissue trophy stack for `species` on `planet`.
fn trophy_tissue(species: &Species, planet: u64) -> Option<Thing> {
    let tissue = species.tissues.first()?;
    let class = Class::of(tissue.kind, PartKind::Torso).unwrap_or(Class::Bone);
    let mut mat = material(class, tissue, Grade::Clean)?;
    mat.strength *= 1.25;
    mat.toughness *= 1.2;
    mat.hardness = (mat.hardness + 1.0).min(10.0);
    let stuff = Stuff::Tissue {
        planet,
        species: species.id.index,
        tissue: 0,
        class,
        grade: Grade::Clean,
        treated: Treatments::default(),
    };
    Some(Thing::Heap(Stack {
        stuff,
        material: mat,
        mass: 3.0 * stuff.unit_mass(),
    }))
}

/// Units of each mineral of [`APEX_TROPHIES`] the animal leaves: what the head of one pickaxe takes.
pub(super) const TROPHY_UNITS: f32 = 3.0;

/// Returns the line that says the animal `who` died, as the toast of a kill reads it: "Slain", who,
/// then what to do after the dash.
pub(super) fn said(who: &str) -> String {
    format!("Slain: {who} — What it dropped lies on the ground.")
}

/// Appends the 5 minerals, [`TROPHY_UNITS`] of each, the 12 heavy bullets and the 4 propellant
/// charges the animal leaves.
pub(super) fn append_cache(shed: &mut Vec<Thing>, species: u16) {
    for mineral in APEX_TROPHIES {
        shed.push(Thing::Heap(Stack {
            stuff: Stuff::Mineral(mineral),
            material: mineral.material(),
            mass: TROPHY_UNITS * mineral.unit_mass(),
        }));
    }
    let ammo = [Mineral::Wolframite, Mineral::Osmium][usize::from(species & 1)];
    shed.push(Thing::Heap(Stack {
        stuff: Stuff::Bullet(ammo),
        material: ammo.material(),
        mass: 12.0 * bullet_mass(ammo),
    }));
    let charge = ChargeKind::BrimstonePowder;
    shed.push(Thing::Heap(Stack {
        stuff: Stuff::Charge(charge),
        material: charge.material(),
        mass: 4.0 * charge.unit_mass(),
    }));
}

/// Drops what the animal leaves into [`Shed`] when this machine killed it, and says in a [`Note`]
/// that it died: by the name of its kind when the species was seen, as an animal with no name before.
pub fn drop_trophy(
    mut slain: MessageReader<BossSlain>,
    terrain: Res<Terrain>,
    mut shed: ResMut<Shed>,
    (mut notes, seen): (MessageWriter<Note>, Option<Res<Seen>>),
) {
    let life = terrain.globe().life();
    for ev in slain.read() {
        let species = life.and_then(|l| l.species.get(usize::from(ev.species)));
        if ev.loot {
            shed.0
                .extend(species.and_then(|s| trophy_tissue(s, ev.planet)));
            append_cache(&mut shed.0, ev.species);
        }
        let known = species.zip(seen.as_deref());
        let known = known.is_some_and(|(species, seen)| seen.has(species.id));
        let who = if known { ev.name.as_str() } else { "an animal" };
        notes.write(Note(said(who)));
    }
}
