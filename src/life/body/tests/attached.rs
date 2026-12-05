//! Tests that no part of a body hangs in the air at rest, read on the bodies as data: every socket
//! lies inside the part it grows from as that part is drawn, deep enough for its shape, on every
//! plan and archetype over many seeds and on the largest animals. Nothing hangs on a part that may
//! not be drawn, and a cut takes all that hangs on the part with it.

use super::{PLANET, PLANS, every, kind, world};
use crate::life::body::kit::seat::{Solid, hold};
use crate::life::body::sink::core;
use crate::life::body::{Body, Part, archetypes, build, hung, limb};
use crate::life::{Guild, Habitat, Plan, Role};

/// Masses in kilograms of the giants checked on top of the sweep, up to the largest bosses.
const GIANTS: [f32; 3] = [5.0e3, 4.0e4, 3.0e5];

/// Calls `check` on the body of every plan and archetype grown to each mass of [`GIANTS`], for a
/// grazer, a hunter and a fruit eater on the ground.
fn giants(mut check: impl FnMut(&Body, (Plan, u8), &Role)) {
    let w = world(1.0, 1.0, 288.0);
    let guilds = [Guild::Grazer, Guild::Hunter, Guild::Frugivore];
    let forms = PLANS
        .into_iter()
        .flat_map(|plan| (0..archetypes(plan)).map(move |a| (plan, a)));
    let cases = GIANTS
        .into_iter()
        .enumerate()
        .flat_map(|(seed, mass)| guilds.map(|g| (seed, mass, g)));
    for (seed, mass, guild) in cases {
        let (role, history) = kind(guild, Habitat::Ground, mass);
        for form in forms.clone() {
            let body = build((PLANET, seed as u64), form, &role, &history, &w);
            check(&body, form, &role);
        }
    }
}

/// Returns how many metres the socket of `part` lacks to hold in `host`, on a species that eats as
/// `guild`, within `slack` metres: 0 when it holds. A joint on the core of its host, between its
/// ends, holds. The root of a limb lies inside its host. Anything else lies as deep as its shape needs,
/// or as deep as the core of a host thinner than that.
fn lack(host: &Part, part: &Part, guild: Guild, slack: f32) -> f32 {
    let centre = core(host, part.socket);
    if centre == part.socket {
        return 0.0;
    }
    let solid = Solid::of(host, guild);
    let want = match limb(part.kind) {
        true => 0.0,
        false => hold(part).min(solid.depth(centre)),
    };
    (want - solid.depth(part.socket) - slack).max(0.0)
}

/// Checks every part of `body` of `form` that has a parent with [`lack`], and returns how many it
/// checked.
fn held(body: &Body, form: (Plan, u8), role: &Role) -> usize {
    let slack = 1e-3 * body.length.max(0.01);
    let mut checked = 0;
    for (i, part) in body.parts.iter().enumerate() {
        let Some(host) = part.parent.map(|p| &body.parts[usize::from(p)]) else {
            continue;
        };
        let short = lack(host, part, role.guild, slack);
        assert!(
            short <= 0.0,
            "{form:?} {:?}: part {i}, a {:?} {:?}, lacks {short} m to hold in its {:?} {:?}, body {} m",
            role.guild,
            part.kind,
            part.shape,
            host.kind,
            host.shape,
            body.length
        );
        checked += 1;
    }
    checked
}

/// Every part of every body is joined to the part it grows from as that part is drawn, from afar
/// and, for what grows from a head, on its near skull: no eye, horn, beak, feeler, frill, plate,
/// tentacle or spike has its root in the air.
#[test]
fn no_part_hangs_in_the_air_at_rest() {
    let mut checked = 0;
    every(|body, form, role| checked += held(body, form, role));
    giants(|body, form, role| checked += held(body, form, role));
    assert!(checked > 30_000, "only {checked} sockets checked");
}

/// A part that carries another is made of the first tissue, which every species has, so no part is
/// drawn on a parent that is not.
#[test]
fn nothing_hangs_on_a_part_that_may_not_be_drawn() {
    every(|body, form, _| {
        for (i, part) in body.parts.iter().enumerate() {
            let host = part.parent.map(|p| &body.parts[usize::from(p)]);
            assert!(
                !host.is_some_and(|host| host.tissue != 0),
                "{form:?} part {i} hangs on a part of tissue {:?}",
                host.map(|host| host.tissue)
            );
        }
    });
}

/// A cut takes the part and all that hangs on it, and nothing else: whatever is left still has its
/// parent, down to the root.
#[test]
fn a_cut_takes_all_that_hangs_on_the_part() {
    every(|body, form, _| {
        for index in 0..body.parts.len().min(64) {
            let gone = hung(&body.parts, index);
            assert_eq!(gone & 1 << index, 1 << index, "{form:?} cut {index} stays");
            for (i, part) in body.parts.iter().enumerate().take(64) {
                let leaves = gone >> i & 1 == 1;
                let orphan = part.parent.is_some_and(|p| gone >> p & 1 == 1);
                assert_eq!(
                    leaves,
                    i == index || orphan,
                    "{form:?} cut {index}: part {i} of {:?}",
                    part.parent
                );
            }
        }
    });
    assert_eq!(hung(&[], 0), 0, "an empty body gives nothing");
}
