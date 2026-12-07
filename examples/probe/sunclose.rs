//! The star of the home system up close, the interface hidden: from 20 of its radii with the naked
//! eye and through a solar filter of density 5, then through the filter from 3 radii, at its limb
//! from 1.2 radii, and from 1.02 radii, a fiftieth of its radius over its surface, with the naked
//! eye and through the filter. Selected with `PROBE_STAGES=sun`; run it on `SMOKE_SEED=57` for a
//! G star and on `SMOKE_SEED=7` for a red dwarf.
//!
//! What to look for: with the naked eye a white disc with a smooth glare and no edge ring; through
//! the filter everything else black, the disc darker at its rim than at its centre (about a quarter
//! of the centre at the very rim of a G star), at 3 radii faint bright network toward the limb, and
//! from 1.02 radii a field of bright granules split by dark lanes, a few tens of pixels each.

use abstractions::render::Filter;
use abstractions::screens::HideHud;

use super::*;

/// Frames a view is held before its shot: the eye adapts and the disc settles.
const SETTLE: u32 = 240;

/// One view: the name of the shot, the distance from the centre of the star in its radii, how far
/// off the centre of the star the nose turns in radians, and the density of the filter.
type View = (&'static str, f64, f64, f32);

/// Holds the ship at the view, on the side of the star the home planet is on, and shoots it.
fn close(world: &mut World, notes: &mut Notes, frame: u32, view: View) -> Act {
    let Some(t) = card_ready(world, notes, frame, true) else {
        return card_wait(frame);
    };
    let (name, radii, off, density) = view;
    if t == 1 {
        world.resource_mut::<HideHud>().0 = true;
        world.insert_resource(Filter { density });
        let body = world.resource::<Location>().body;
        let time = world.resource::<abstractions::space::Clock>().seconds;
        let universe = world.resource::<Universe>();
        let radius = universe.system(body.star).star.radius;
        let out = universe.planet_position(body, time).normalize();
        let side = out.cross(DVec3::Y).normalize_or(DVec3::X);
        let pos = out * radius * radii;
        aim(world, pos, pos - out * off.cos() + side * off.sin());
        eprintln!("PROBE sun {name}: {radii} radii of {radius} m, filter {density}");
    }
    match t {
        SETTLE => {
            hygiene(world, name);
            world.insert_resource(Filter::default());
            Act::Shoot(name.into())
        }
        _ => Act::Wait,
    }
}

/// The star from 20 radii, naked eye.
pub fn sun_far(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(world, notes, frame, ("Z1-sun-20r", 20.0, 0.0, 0.0))
}

/// The star from 20 radii through the filter.
pub fn sun_far_filter(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(world, notes, frame, ("Z2-sun-20r-filter", 20.0, 0.0, 5.0))
}

/// The star from 3 radii through the filter.
pub fn sun_near_filter(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(world, notes, frame, ("Z3-sun-3r-filter", 3.0, 0.0, 5.0))
}

/// The limb of the star from 1.2 radii through the filter.
pub fn sun_limb_filter(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(world, notes, frame, ("Z4-sun-limb-filter", 1.2, 0.95, 5.0))
}

/// The surface of the star from 1.02 radii, naked eye.
pub fn sun_surface(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(world, notes, frame, ("Z5-sun-surface", 1.02, 0.0, 0.0))
}

/// The surface of the star from 1.02 radii through the filter.
pub fn sun_surface_filter(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    close(
        world,
        notes,
        frame,
        ("Z6-sun-surface-filter", 1.02, 0.0, 5.0),
    )
}
