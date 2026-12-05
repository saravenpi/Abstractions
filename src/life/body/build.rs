//! Building a body from its plan, archetype, role, history and world.

use super::super::{Guild, Habitat, History, Plan, Role, World};
use super::frame::{frame, length};
use super::head::Kin;
use super::kit::{Kit, MAX_PARTS};
use super::make::Make;
use super::rules::traits;
use super::{Body, Locomotion, crystal, feature, radial, segmented, skeletal, soft};

pub use super::skeletal::{pick, skeleton};
use crate::universe::hash::{Rng, child};

/// Salt of the dice of a body, apart from the other uses of the species seed.
const SALT: u64 = 0xB0D7;

/// Returns the number of archetypes of `plan`. Archetype numbers wrap around it.
pub fn archetypes(plan: Plan) -> u8 {
    match plan {
        Plan::Skeletal => skeletal::COUNT,
        Plan::Segmented => segmented::COUNT,
        Plan::Radial => radial::COUNT,
        Plan::Amorphous => soft::AMORPHOUS,
        Plan::Colonial => soft::COLONIAL,
        Plan::Crystalline => crystal::COUNT,
    }
}

/// Returns the body of a species whose `form` is its plan and archetype, with `role` and `history` on `world`.
///
/// A producer has an empty body: flora draws it. Every other body follows the rule table in `rules`,
/// keeps its parts parents first and mirrors every part off the centre line. A vertebrate is built with
/// a few parts kept free, then grows its focal feature in them and gets its muscle masses.
pub fn build(seed: u64, form: (Plan, u8), role: &Role, history: &History, world: &World) -> Body {
    if role.guild == Guild::Producer {
        return finish(Kit::new(0, role.guild).body, form.0, role.habitat);
    }
    let (cap, t) = (cap(form), traits(role, history, world));
    let mut m = Make {
        kit: Kit::new(cap - feature::room(form), role.guild),
        t,
        guild: role.guild,
        habitat: role.habitat,
        kin: Kin::of(form, t.wing.is_some()),
        rng: Rng::new(child(seed, SALT)),
    };
    plan(&mut m, form);
    m.kit.cap = cap;
    feature::anatomy(&mut m, form, feature::cause(role, history, world));
    finish(m.kit.body, form.0, role.habitat)
}

/// Returns the most parts a body of `form` may hold: fewer for the segmented crawler.
fn cap((plan, archetype): (Plan, u8)) -> usize {
    match plan == Plan::Segmented && archetype % segmented::COUNT == 0 {
        true => segmented::CRAWLER_PARTS,
        false => MAX_PARTS,
    }
}

/// Builds the parts of a body of `form`, its plan and archetype, into `m`.
fn plan(m: &mut Make, (plan, archetype): (Plan, u8)) {
    match plan {
        Plan::Skeletal => skeletal::build(m, archetype),
        Plan::Segmented => segmented::build(m, archetype),
        Plan::Radial => radial::build(m, archetype),
        Plan::Amorphous => soft::amorphous(m, archetype),
        Plan::Colonial => soft::colonial(m, archetype),
        Plan::Crystalline => crystal::build(m, archetype),
    }
}

/// Returns `body` with its motion model, its length and its hip height filled in.
fn finish(mut body: Body, plan: Plan, habitat: Habitat) -> Body {
    body.locomotion = locomotion(&body, plan, habitat);
    body.length = length(&body.parts);
    body.height = match body.legs.first() {
        Some(leg) => frame(&body.parts, usize::from(leg.bones[0])).0.y,
        None => body.parts.first().map_or(0.0, |p| p.socket.y),
    };
    body
}

/// Returns the motion model of `body`: wings fly, then the plan decides, then water swims and legless
/// bodies slither.
fn locomotion(body: &Body, plan: Plan, habitat: Habitat) -> Locomotion {
    match plan {
        _ if body.wings.is_some() => Locomotion::Fly,
        Plan::Radial if body.legs.is_empty() => Locomotion::Pulse,
        Plan::Amorphous => Locomotion::Ooze,
        Plan::Colonial => Locomotion::Swarm,
        Plan::Crystalline => Locomotion::Tumble,
        _ if habitat == Habitat::Water => Locomotion::Swim,
        _ if body.legs.is_empty() => Locomotion::Slither,
        _ => Locomotion::Walk,
    }
}
