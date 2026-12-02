//! What a blow looks like: the marks a [`Hit`] leaves, by its [`Blow`] and its [`Weight`]. Each
//! blow has a shape and a colour of its own, and the weight scales the size, the life and the
//! count of the marks, adds a ring from a heavy blow on and a flash over the picture for a
//! crushing one or a kill.

use bevy::prelude::*;

use super::tune::{FLASH_LIFE, FLASH_PEAK, GUARD, REDUCED, WEIGHED};
use crate::combat::{Blow, Hit, Weight};

/// Effects one event leaves at most.
pub const PLAN: usize = 4;

/// The shape of an effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A star of this many spikes that faces the eye: the mark of a blow.
    Star(u8),
    /// A ring that faces the eye and runs out: the shock of a heavy blow.
    Ring,
    /// A ring laid on the ground that runs out.
    Floor,
    /// This many sparks thrown out of the struck surface.
    Streaks(u8),
    /// Three parallel slashes across the contact: the mark of claws.
    Rake,
    /// Lines from where a body was to where it is: the trace of a dodge.
    Dash,
    /// A flash over the whole picture.
    Flash,
    /// Cracks laid on the ground that fade.
    Cracks,
    /// This many puffs of dust that rise and spread.
    Puffs(u8),
}

/// One effect to start: its shape, colour, size and life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// Its shape.
    pub form: Form,
    /// Linear RGB colour; above 1 it glows.
    pub colour: Vec3,
    /// Its size in metres; for a [`Form::Flash`] its peak opacity, and for a [`Form::Dash`] the
    /// width of its lines.
    pub size: f32,
    /// Seconds it lasts.
    pub life: f32,
}

/// The effects one event leaves.
pub type Plan = [Option<Spec>; PLAN];

/// The white flash over the picture of a crushing blow, a parry and a kill.
pub const FLASH: Spec = Spec {
    form: Form::Flash,
    colour: Vec3::ONE,
    size: FLASH_PEAK,
    life: FLASH_LIFE,
};

/// Returns the size, the life, the spikes and the rank (0, 1 or 2) of the mark of a blow of
/// `weight`.
pub fn weighed(weight: &Weight) -> (f32, f32, u8, usize) {
    let rank = match weight {
        Weight::Light => 0,
        Weight::Heavy => 1,
        Weight::Crushing => 2,
    };
    let (size, life, spikes) = WEIGHED[rank];
    (size, life, spikes, rank)
}

/// Returns the colour of the mark of `blow`: white for a slash, a hot yellow for a thrust and a
/// shot, orange for a blunt blow and a blast, red for teeth, rose for claws, green for spit.
pub fn tint(blow: &Blow) -> Vec3 {
    let rgb = match blow {
        Blow::Slash => [2.4, 2.4, 2.2],
        Blow::Pierce => [2.6, 2.2, 1.4],
        Blow::Blunt => [2.8, 1.6, 0.6],
        Blow::Shot => [2.8, 2.2, 0.9],
        Blow::Blast => [3.0, 1.4, 0.4],
        Blow::Bite => [2.4, 0.5, 0.4],
        Blow::Claw => [2.2, 0.7, 1.2],
        Blow::Spit => [1.2, 2.2, 0.5],
    };
    Vec3::from_array(rgb)
}

/// Returns the shape of the mark of `blow` of `spikes`: three slashes for claws, four long spikes
/// for a thrust, a star for the rest.
fn lead(blow: &Blow, spikes: u8) -> Form {
    match blow {
        Blow::Claw => Form::Rake,
        Blow::Pierce => Form::Star(4),
        _ => Form::Star(spikes),
    }
}

/// Returns the marks of a blow of `size` metres and `life` seconds taken on a guard: a small cold
/// star and its sparks, and a ring when it `broke` the guard.
fn guard(size: f32, life: f32, broke: bool) -> Plan {
    let colour = Vec3::from_array(GUARD);
    let spec = |form, (scale, long): (f32, f32)| Spec {
        form,
        colour,
        size: size * scale,
        life: life * long,
    };
    [
        Some(spec(Form::Star(6), (0.8, 0.8))),
        Some(spec(Form::Streaks(8), (1.2, 1.0))),
        broke.then(|| spec(Form::Ring, (2.5, 1.5))),
        None,
    ]
}

/// Returns the marks of `hit`: its star or its slashes, its sparks, a ring from a heavy blow, a
/// break or a kill on (laid on the ground for a blast or a crushing blunt blow), and a flash over
/// the picture for a crushing blow, a blast or a kill.
pub fn of_hit(hit: &Hit) -> Plan {
    let (size, life, spikes, rank) = weighed(&hit.weight);
    if hit.guarded {
        return guard(size, life, hit.broke);
    }
    let colour = tint(&hit.blow);
    let spec = |form, (scale, long): (f32, f32)| Spec {
        form,
        colour,
        size: size * scale,
        life: life * long,
    };
    let blast = matches!(hit.blow, Blow::Blast);
    let floor = blast || (rank == 2 && matches!(hit.blow, Blow::Blunt));
    let ring = if floor { Form::Floor } else { Form::Ring };
    let sparks = if hit.killed { 12 } else { spikes };
    let wide = if hit.killed { 3.0 } else { 2.0 };
    [
        Some(spec(lead(&hit.blow, spikes), (1.0, 1.0))),
        Some(spec(Form::Streaks(sparks), (1.4, 1.3))),
        (rank >= 1 || hit.broke || hit.killed || blast).then(|| spec(ring, (wide, 1.5))),
        (rank == 2 || hit.killed || blast).then_some(FLASH),
    ]
}

/// Returns `plan` as the flashes setting keeps it: whole when `full`, else without its flash over
/// the picture and with its other marks dimmed to [`REDUCED`].
pub fn kept(plan: Plan, full: bool) -> Plan {
    if full {
        return plan;
    }
    plan.map(|spec| {
        spec.filter(|s| s.form != Form::Flash).map(|s| Spec {
            colour: s.colour * REDUCED,
            ..s
        })
    })
}
