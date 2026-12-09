//! Asteroid shape tests: a seed gives one mesh, the forms have their own outlines, and no vertex
//! strays from its rock.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::form::{Form, radius};
use super::rocks::{MESHES, pool_seed, shape::rock};
use super::tune::ROCK_LEVEL;

/// Returns the vertex positions of `mesh`.
fn corners(mesh: &Mesh) -> Vec<Vec3> {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(VertexAttributeValues::as_float3)
        .expect("a rock has positions")
        .iter()
        .map(|p| Vec3::from_array(*p))
        .collect()
}

/// Returns the largest absolute coordinate of the rock of `form` on each axis.
fn reach(form: Form) -> Vec3 {
    let (seed, _) = pool_seed(0);
    corners(&rock(seed, form, ROCK_LEVEL))
        .iter()
        .fold(Vec3::ZERO, |most, p| most.max(p.abs()))
}

#[test]
fn a_seed_gives_the_same_rock() {
    let (seed, form) = pool_seed(1);
    assert_eq!(
        corners(&rock(seed, form, ROCK_LEVEL)),
        corners(&rock(seed, form, ROCK_LEVEL))
    );
}

#[test]
fn the_pool_meshes_differ() {
    let (first, form) = pool_seed(0);
    let (second, _) = pool_seed(1);
    assert_ne!(
        corners(&rock(first, form, ROCK_LEVEL)),
        corners(&rock(second, form, ROCK_LEVEL))
    );
}

#[test]
fn every_vertex_stays_within_its_rock() {
    for i in 0..MESHES {
        let (seed, form) = pool_seed(i);
        for p in corners(&rock(seed, form, ROCK_LEVEL)) {
            let r = p.length();
            assert!((0.2..=2.0).contains(&r), "{form:?}: vertex at {r}");
        }
    }
}

#[test]
fn the_forms_have_their_own_outlines() {
    let rounded = reach(Form::Rounded);
    let elongated = reach(Form::Elongated);
    let contact = reach(Form::Contact);
    assert!(elongated.x > 1.4 * elongated.z, "elongated: {elongated}");
    assert!(contact.z > 1.4 * contact.x, "contact: {contact}");
    assert!(
        (0.7..1.4).contains(&(rounded.z / rounded.x)),
        "rounded: {rounded}"
    );
}

#[test]
fn a_contact_binary_pinches_at_its_neck() {
    assert!(radius(Form::Contact, Vec3::X) < 0.6 * radius(Form::Contact, Vec3::Z));
}
