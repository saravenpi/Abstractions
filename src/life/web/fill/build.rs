//! The body of a filled species: the empty body of a producer, and the built body of every consumer.

use crate::life::body::{self, Body, Locomotion};
use crate::life::chem::Setting;
use crate::life::{Guild, History, Plan, Role};

/// Returns the body of a species with `role` and `history` on the planet of `setting`: the empty body
/// for a producer, a built one for every other guild.
pub(super) fn built(
    ids: (u64, u64),
    form: (Plan, u8),
    role: &Role,
    history: &History,
    setting: &Setting,
) -> Body {
    match role.guild {
        Guild::Producer => empty(),
        _ => body::build(ids, form, role, history, &setting.world),
    }
}

/// Returns the empty body every producer has.
fn empty() -> Body {
    Body {
        parts: Vec::new(),
        legs: Vec::new(),
        spine: None,
        neck: None,
        tail: None,
        tentacles: Vec::new(),
        wings: None,
        locomotion: Locomotion::Walk,
        length: 0.0,
        height: 0.0,
        features: Vec::new(),
        masses: Vec::new(),
        focal: None,
        trunk: None,
    }
}
