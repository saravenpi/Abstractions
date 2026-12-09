//! The forms of the asteroids of a belt: a rounded lump, an elongated rock and a contact binary,
//! each with the relief its surface shows. A form sets the outline of the mesh; the seed of the
//! mesh sets its ridges and craters.

use bevy::prelude::*;

use super::tune::{CONTACT_BLEND, CONTACT_LOBE, CONTACT_OFFSET, RELIEF, STRETCH};

/// The three forms an asteroid mesh takes, in the order the pool deals them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A rounded lump, nearly a ball.
    Rounded,
    /// A rock stretched along one axis.
    Elongated,
    /// Two lobes fused at a neck, the outline of a contact binary.
    Contact,
}

/// The forms, dealt out to the pool of meshes in turn.
pub const FORMS: [Form; 3] = [Form::Rounded, Form::Elongated, Form::Contact];

/// The relief of a surface, as shares of its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relief {
    /// Share of the radius the ridges push the surface by.
    pub ridge: f32,
    /// Share of the radius the crater bowls dig and rim the surface by.
    pub crater: f32,
    /// Lowest light a cavity keeps, from 0 to 1.
    pub ao: f32,
}

impl Form {
    /// Returns the stretch of the unit mesh along its three axes.
    pub fn stretch(self) -> Vec3 {
        match self {
            Form::Elongated => Vec3::from_array(STRETCH),
            Form::Rounded | Form::Contact => Vec3::ONE,
        }
    }

    /// Returns the relief of the surface of this form.
    pub fn relief(self) -> Relief {
        let [ridge, crater, ao] = RELIEF[self as usize];
        Relief { ridge, crater, ao }
    }
}

/// Returns the distance from the centre to the outline of `form` along unit `dir`, in radii of
/// its unit size: 1 for the rounded forms, and the fused outline of two lobes for a contact
/// binary, scaled so its longest reach is 1.
pub fn radius(form: Form, dir: Vec3) -> f32 {
    match form {
        Form::Contact => {
            let lobes = (
                lobe(dir, Vec3::Z * CONTACT_OFFSET),
                lobe(dir, -Vec3::Z * CONTACT_OFFSET),
            );
            smooth_max(lobes.0, lobes.1, CONTACT_BLEND) / (CONTACT_OFFSET + CONTACT_LOBE)
        }
        Form::Rounded | Form::Elongated => 1.0,
    }
}

/// Returns the distance along unit `dir` from the origin to where the ray leaves a sphere of
/// radius [`CONTACT_LOBE`] centred on `centre`.
fn lobe(dir: Vec3, centre: Vec3) -> f32 {
    let along = dir.dot(centre);
    let inside = CONTACT_LOBE * CONTACT_LOBE - centre.length_squared() + along * along;
    along + inside.max(0.0).sqrt()
}

/// Returns the polynomial smooth maximum of `a` and `b`, blended over the width `k`.
fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
    b + (a - b) * h + k * h * (1.0 - h)
}
