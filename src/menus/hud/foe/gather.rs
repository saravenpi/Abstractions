//! Finding the animals that carry a strip this frame: only the one aimed at, the one fought and
//! the one locked on to, on screen within [`FAR`] metres. A boss never carries one: its name and
//! health show once, in the bar at the top. The head of the animal locked on to is found too, for
//! its mark.

use bevy::prelude::*;

use super::super::onscreen::place::Frustum;
use super::lay::{FAR, Found};
use super::pick::{looked, named};
use super::place::{Bounds, over, rooted, top};
use crate::fauna::{Beast, BossMind, Live};
use crate::space::{Anchor, Placed};

/// The living animals with their pose, their render place and whether each is a boss.
pub(super) type Animals<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Beast,
        &'static Transform,
        Option<&'static Placed>,
        Has<BossMind>,
    ),
    Live,
>;

/// What the labels read of the animals: the living ones, the parts of their bodies and where
/// render space sits.
pub(super) type Herd<'a, 'w, 's> = (&'a Animals<'w, 's>, &'a Bounds<'w, 's>, Option<&'a Anchor>);

/// Fills `found` with the animals that carry a strip on screen within [`FAR`] metres: the one
/// looked at and the `fought` and `locked` ones of `foes`, never a boss. Returns where the head of
/// the `locked` animal shows on screen, when it does.
pub(super) fn gather(
    found: &mut Vec<Found>,
    (camera, screen, frustum): (&GlobalTransform, Vec2, Frustum),
    (beasts, parts, anchor): Herd,
    (fought, locked): (Option<Entity>, Option<Entity>),
) -> Option<Vec2> {
    let (eye, dir) = (camera.translation(), camera.forward().as_vec3());
    let heads = || {
        beasts
            .iter()
            .filter_map(move |(animal, beast, transform, placed, boss)| {
                let root = rooted(anchor, transform, placed);
                let (foot, head) = top(&root, beast.motion.root.place, &beast.parts, parts);
                (foot.distance(eye) <= FAR).then_some((animal, beast, foot, head, boss))
            })
    };
    let keen = looked(
        heads().map(|(a, _, foot, head, _)| (a, (foot + head) / 2.0)),
        (eye, dir),
    );
    found.clear();
    found.extend(heads().filter_map(|(animal, beast, _, head, boss)| {
        named(animal, boss, [keen, fought, locked]).then_some(())?;
        Some(Found {
            species: beast.index,
            health: beast.wits.health.share(),
            pos: over(head, camera, (frustum, screen))?,
            distance: eye.distance(head),
            keen: true,
        })
    }));
    let (_, _, _, head, _) = heads().find(|(animal, ..)| Some(*animal) == locked)?;
    over(head, camera, (frustum, screen))
}
