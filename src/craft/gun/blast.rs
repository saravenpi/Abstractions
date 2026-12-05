//! The blast of a launcher shell or an explosive round: where it stops, every animal with a part
//! inside the radius takes one blunt blow at its nearest part, weaker with the square of the share
//! of the radius it is from the centre. A shell of poison, fire or shock carries its load to each.

use bevy::prelude::*;

use super::load::Load;
use super::load::tune::BURST_SHARE;
use super::tune::BLAST_JOULES;
use crate::avatar::strike::sense::Parts;
use crate::avatar::strike::{Hit, Outcome, Tip};
use crate::craft::build::{Blow, Intent, Mode};
use crate::fauna::Live;

/// Most animals one blast strikes.
const MOST: usize = 8;

/// One animal in reach of a blast: the animal, its nearest part, that part's centre, its distance.
type Near = (Entity, Entity, Vec3, f32);

/// Keeps `found` in `near`: in place of a farther part of the same animal, or in a free slot.
fn keep(near: &mut [Option<Near>; MOST], found: Near) {
    let same = near.iter().position(|n| n.is_some_and(|n| n.0 == found.0));
    let slot = same.or_else(|| near.iter().position(Option::is_none));
    if let Some(at) = slot
        && near[at].is_none_or(|n| n.3 > found.3)
    {
        near[at] = Some(found);
    }
}

/// Returns the blunt blow a blast of a round of `load` and `radius` metres lands `distance` metres
/// from its centre: the full blast of a shell, [`BURST_SHARE`] of it for an explosive bullet or
/// arrow.
pub fn blast_blow(distance: f32, radius: f32, load: Load) -> Blow {
    let fall = (1.0 - distance / radius.max(f32::EPSILON)).clamp(0.0, 1.0);
    let share = if load == Load::Explosive {
        BURST_SHARE
    } else {
        1.0
    };
    Blow {
        energy: BLAST_JOULES * share * fall * fall,
        mode: Mode::Blunt,
        width: 0.2,
        area: 0.04,
        hardness: 2.5,
        dull: false,
    }
}

/// Strikes every living animal with a part within `radius` of `at`, as blows by `by` of a round of
/// `load`.
pub fn burst(
    (parts, creatures): (&Parts, &Query<(), Live>),
    at: Vec3,
    (radius, by, load): (f32, Entity, Load),
    hits: &mut MessageWriter<Hit>,
) {
    let mut near: [Option<Near>; MOST] = [None; MOST];
    for (part, placed, aabb, of) in parts.iter() {
        let centre = placed.transform_point(Vec3::from(aabb.center));
        let distance = centre.distance(at);
        if distance <= radius && creatures.get(of.parent()).is_ok() {
            keep(&mut near, (of.parent(), part, centre, distance));
        }
    }
    for (victim, part, centre, distance) in near.into_iter().flatten() {
        hits.write(Hit {
            attacker: by,
            item: u32::MAX,
            victim,
            part,
            at: centre,
            along: (centre - at).normalize_or(Vec3::Y),
            blow: blast_blow(distance, radius, load),
            intent: Intent::Crush,
            tip: Tip {
                stiffness: 30.0,
                mass: 0.5,
            },
            outcome: Outcome::Clean,
            load,
        });
    }
}
