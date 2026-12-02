//! What the impact sounds read of the bodies in a fight: where a body is, which animal it is or is
//! part of, and what its outer layer is made of.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::kind::Matter;
use crate::craft::matter::Class;
use crate::fauna::bleed::outer;
use crate::fauna::{Beast, Part};
use crate::life::Species;
use crate::life::body::PartKind;
use crate::world::Terrain;

/// The bodies of a fight, as the sounds need them.
#[derive(SystemParam)]
pub struct Bodies<'w, 's> {
    /// The animals.
    beasts: Query<'w, 's, &'static Beast>,
    /// The parts of animals, each under its animal.
    parts: Query<'w, 's, &'static ChildOf, With<Part>>,
    /// Where every body is drawn.
    places: Query<'w, 's, &'static GlobalTransform>,
    /// The planet, whose life holds the species.
    terrain: Option<Res<'w, Terrain>>,
}

/// Returns the matter of the outer layer of `species`: that of its torso, or of its first part.
pub fn coat(species: &Species) -> Matter {
    let parts = &species.body.parts;
    let torso = parts.iter().find(|part| part.kind == PartKind::Torso);
    let Some(part) = torso.or(parts.first()) else {
        return Matter::Flesh;
    };
    let tissue = species.tissues.get(usize::from(part.tissue));
    let class = tissue.and_then(|tissue| Class::of(tissue.kind, part.kind));
    Matter::of(outer(class, part.kind))
}

impl Bodies<'_, '_> {
    /// Returns the animal `entity` is, or the animal it is a part of.
    pub fn beast(&self, entity: Entity) -> Option<&Beast> {
        let root = self.parts.get(entity).map_or(entity, ChildOf::parent);
        self.beasts.get(root).ok()
    }

    /// Returns the species of the animal `entity` is, or is a part of.
    pub fn species(&self, entity: Entity) -> Option<&Species> {
        let beast = self.beast(entity)?;
        let life = self.terrain.as_deref()?.globe().life()?;
        life.species.get(usize::from(beast.index))
    }

    /// Returns what `entity` is made of on the outside: the coat of its species for an animal, the
    /// plate of the robot for anything else a blow can strike.
    pub fn matter(&self, entity: Entity) -> Matter {
        match self.beast(entity) {
            Some(_) => self.species(entity).map_or(Matter::Flesh, coat),
            None => Matter::Robot,
        }
    }

    /// Returns where `entity` is drawn, in render space.
    pub fn at(&self, entity: Entity) -> Option<Vec3> {
        self.places
            .get(entity)
            .ok()
            .map(GlobalTransform::translation)
    }
}
