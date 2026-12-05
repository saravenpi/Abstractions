//! Checks that a grown plant solid all through, a stalk and cap or a crystal lattice, holds every part
//! a walking body meets in its collider, and that the other grown plants keep the collider of their
//! carrier.

use bevy::prelude::*;

use super::tests::looks;
use super::{habit, page, soup, spread};
use crate::world::props::trunk_collider_on;
use crate::world::scatter::{Placement, Rig};

/// Metres a part of the mesh may stand out of the collider.
const OUT: f32 = 0.01;

/// Returns the placement at the origin, at reference size, of the grown plant of architecture `arch`
/// whose look is placement variant `variant`.
fn placed(arch: u8, variant: u16) -> Placement {
    Placement {
        pos: Vec3::ZERO,
        yaw: 0.0,
        scale: 1.0,
        plant: habit(arch).carrier,
        variant,
        lean: Vec2::ZERO,
    }
}

/// Every vertex of a stalk and cap or a lattice under the band of its height lies in its collider.
#[test]
fn stalks_and_lattices_are_solid_all_through() {
    for look in looks()
        .into_iter()
        .filter(|l| matches!(l.dials.architecture, 5 | 7))
    {
        let variant = page(look);
        let [_, band] = spread(variant).expect("solid all through");
        let arch = look.dials.architecture;
        let body = trunk_collider_on(&[placed(arch, variant)], &Rig::PLAIN).expect("a collider");
        let mesh = soup(variant).expect("a page");
        for p in mesh
            .positions
            .iter()
            .map(|p| Vec3::from(*p))
            .filter(|p| (0.0..=band).contains(&p.y))
        {
            let (near, inside) = body.project_point(Vec3::ZERO, Quat::IDENTITY, p, true);
            let out = if inside { 0.0 } else { near.distance(p) };
            assert!(
                out <= OUT,
                "architecture {arch} stands {out} m out of its collider at {p}"
            );
        }
    }
}

/// The other grown plants are not solid all through: trees keep their trunk, the low plants their
/// carrier's collider or none.
#[test]
fn other_grown_plants_keep_their_carrier() {
    for look in looks()
        .into_iter()
        .filter(|l| !matches!(l.dials.architecture, 5 | 7))
    {
        assert_eq!(
            spread(page(look)),
            None,
            "architecture {}",
            look.dials.architecture
        );
    }
}
