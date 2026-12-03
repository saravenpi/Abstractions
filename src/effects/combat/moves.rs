//! The marks of what is not a blow landing: a parry, a dodge, the glint of a heavy windup, and the
//! cracks a stomp lays on its ground, and how hard a shock of the ground shakes a view.

use bevy::prelude::*;

use super::look::{FLASH, Form, Plan, Spec};
use super::tune::{
    CRACK_LIFE, CRACK_SIZE, CRACK_TONE, DASH, DASH_LOOK, GLINT, GLINT_LOOK, PARRY, PERIL,
    PERIL_LOOK, SHAKE,
};
use super::{Quake, Shock};

/// Returns the marks of a parry: a large white star, a ring and a flash over the picture.
pub fn parry() -> Plan {
    let colour = Vec3::from_array(PARRY);
    let spec = |form, size, life| Spec {
        form,
        colour,
        size,
        life,
    };
    [
        Some(spec(Form::Star(12), 1.0, 0.3)),
        Some(spec(Form::Ring, 1.6, 0.35)),
        Some(FLASH),
        None,
    ]
}

/// Returns the marks of a dodge: lines from where the body was to where it is.
pub fn dodge() -> Plan {
    let dash = Spec {
        form: Form::Dash,
        colour: Vec3::from_array(DASH),
        size: DASH_LOOK.0,
        life: DASH_LOOK.1,
    };
    [Some(dash), None, None, None]
}

/// Returns the mark of a windup to be wary of: a red four-spiked glint over the body for a heavy
/// blow a guard can parry, or for a `perilous` one, which a guard can only block, the one shared
/// warning of a larger crimson eight-spiked star in a ring, as Sekiro shows one sign for every
/// perilous attack.
pub fn glint(perilous: bool) -> Plan {
    let (form, colour, (size, life)) = match perilous {
        true => (Form::Star(8), PERIL, PERIL_LOOK),
        false => (Form::Star(4), GLINT, GLINT_LOOK),
    };
    let star = Spec {
        form,
        colour: Vec3::from_array(colour),
        size,
        life,
    };
    let ring = Spec {
        form: Form::Ring,
        size: 1.5 * size,
        ..star
    };
    [Some(star), perilous.then_some(ring), None, None]
}

/// Returns the marks of `quake` on the canvas: the cracks of a stomp or a blast, laid on its ground.
/// The dust, the spray and the mist of a shock are soft sprites ([`super::dust`]), not marks.
pub fn of_quake(quake: &Quake) -> Plan {
    let cracks = Spec {
        form: Form::Cracks,
        colour: Vec3::from_array(quake.colour) * CRACK_TONE,
        size: (quake.size * CRACK_SIZE.0).clamp(CRACK_SIZE.1, CRACK_SIZE.2),
        life: CRACK_LIFE,
    };
    match quake.shock {
        Shock::Stomp | Shock::Blast => [Some(cracks), None, None, None],
        Shock::Step | Shock::Splash => [None; 4],
    }
}

impl Quake {
    /// Returns how much this shock shakes a view `distance` metres away, 0 to 1: in full for a shock
    /// of [`SHAKE`] metres of reach at its foot, less the farther out, nothing past that many
    /// reaches. A splash shakes nothing.
    pub fn shake(&self, distance: f32) -> f32 {
        if self.shock == Shock::Splash {
            return 0.0;
        }
        let strength = (self.size / SHAKE.0).min(1.0);
        let near = 1.0 - distance / (SHAKE.1 * self.size.max(1e-3));
        strength * near.clamp(0.0, 1.0)
    }
}
