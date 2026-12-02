//! Which species the player has seen. An animal counts as seen once a drawn [`Creature`] of it
//! came within [`SIGHT`] metres of the robot; the plants of a living planet count as seen once
//! the robot stands on it. The list is kept in the world file and read back when the world opens.
//! For a world on a server it is kept on this machine instead (`super::kept`).

use std::collections::HashSet;

use bevy::prelude::*;

use super::super::Creature;
use super::kept;
use crate::condition::Condition;
use crate::life::{Guild, Life, Species, SpeciesId};
use crate::player::Player;
use crate::saves::{ActiveWorld, SaveDir, Unsaved};
use crate::ui::{Icon, Toast, Weight};
use crate::world::Terrain;

/// Distance in metres within which a creature counts as seen.
pub const SIGHT: f32 = 40.0;

/// What an animal is called while its species is not in the field guide yet.
pub const STRANGER: &str = "Unknown animal";

/// The species the player has seen in the world being played, on every planet.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen(HashSet<SpeciesId>);

impl Seen {
    /// Marks `species` as seen and returns true when it was not seen before. The live runtime
    /// may call it for any sighting the guide does not catch itself.
    pub fn mark(&mut self, species: SpeciesId) -> bool {
        self.0.insert(species)
    }

    /// Returns true when `species` was seen.
    pub fn has(&self, species: SpeciesId) -> bool {
        self.0.contains(&species)
    }

    /// Returns what the player calls an animal of `species`: the name of its kind once the species
    /// was seen, and [`STRANGER`] before. Nothing else of it is known from meeting it.
    pub fn called<'a>(&self, species: &'a Species) -> &'a str {
        if self.has(species.id) {
            &species.name
        } else {
            STRANGER
        }
    }

    /// Returns how many species of `life` were seen.
    pub fn count(&self, life: &Life) -> usize {
        life.species.iter().filter(|s| self.has(s.id)).count()
    }
}

/// Returns the species of `life` the robot sees from where it stands: every plant, and the
/// species of each creature at `creatures` within `reach` metres of `robot`, which is [`SIGHT`] for
/// a whole head and less for a hurt one.
pub fn sighted<'a>(
    life: &'a Life,
    robot: Vec3,
    creatures: impl Iterator<Item = (SpeciesId, Vec3)> + 'a,
    reach: f32,
) -> impl Iterator<Item = SpeciesId> + 'a {
    let plants = life
        .species
        .iter()
        .filter(|s| s.role.guild == Guild::Producer)
        .map(|s| s.id);
    let near = creatures
        .filter(move |(_, at)| at.distance_squared(robot) <= reach * reach)
        .map(|(species, _)| species);
    plants.chain(near)
}

/// Returns the toast for the first sight of `species`: one more entry in the field guide, named
/// under it. Several at once count up in one toast.
fn entry(life: &Life, species: SpeciesId) -> Toast {
    let named = life.species.iter().find(|known| known.id == species);
    let toast = Toast::note(Icon::Guide, "Field guide +1").weighing(Weight::Good);
    match named {
        Some(known) => toast.with_detail(known.name.clone()),
        None => toast,
    }
}

/// Marks what the robot on foot sees on its planet. It changes [`Seen`] only for a new species.
pub(super) fn sight(
    terrain: Option<Res<Terrain>>,
    robot: Query<&GlobalTransform, With<Player>>,
    creatures: Query<(&Creature, &GlobalTransform)>,
    (mut seen, mut toasts): (ResMut<Seen>, Option<MessageWriter<Toast>>),
    condition: Option<Res<Condition>>,
) {
    let (Some(terrain), Ok(robot)) = (terrain, robot.single()) else {
        return;
    };
    let Some(life) = terrain.globe().life() else {
        return;
    };
    let near = creatures
        .iter()
        .map(|(c, at)| (c.species, at.translation()));
    let reach = SIGHT * condition.map_or(1.0, |condition| condition.scan());
    for species in sighted(life, robot.translation(), near, reach) {
        if !seen.has(species) {
            seen.mark(species);
            if let Some(toasts) = &mut toasts {
                toasts.write(entry(life, species));
            }
        }
    }
}

/// Where the field guide of a server world is kept, when the world is one.
type Remote<'w> = (Option<Res<'w, Unsaved>>, Option<Res<'w, SaveDir>>);

/// Reads the seen species of the world that was just made active: from its file, or for a world on
/// a server from the file of this machine, so a guest who comes back still knows the animals met.
/// A world without any starts with none.
pub(super) fn load(
    active: Option<Res<ActiveWorld>>,
    (unsaved, dir): Remote,
    mut seen: ResMut<Seen>,
) {
    let Some(active) = active.filter(|active| active.is_added()) else {
        return;
    };
    let save = &active.0.save;
    let own = match (unsaved, dir) {
        (Some(_), Some(dir)) => kept::read(&kept::path(&dir.0, save)),
        _ => None,
    };
    *seen = Seen(
        own.unwrap_or_else(|| save.seen.clone())
            .into_iter()
            .collect(),
    );
}

/// Writes the seen species into the active world whenever they change, so the next save keeps them.
/// For a world on a server it also writes the file of this machine, once the world is loaded.
pub(super) fn store(seen: Res<Seen>, active: Option<ResMut<ActiveWorld>>, (unsaved, dir): Remote) {
    let Some(mut active) = active.filter(|_| seen.is_changed()) else {
        return;
    };
    let mut saved: Vec<SpeciesId> = seen.0.iter().copied().collect();
    saved.sort();
    if let (Some(_), Some(dir), false) = (unsaved, dir, active.is_added()) {
        let path = kept::path(&dir.0, &active.0.save);
        if let Err(error) = kept::write(&path, &saved) {
            warn!(
                "could not keep the field guide in {}: {error}",
                path.display()
            );
        }
    }
    if active.0.save.seen != saved {
        active.0.save.seen = saved;
    }
}
