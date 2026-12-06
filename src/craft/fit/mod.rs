//! Fittings: what a ship carries on the mount points of its hull, and the three physical budgets
//! each one spends: mass, which the flight feels; electric power, which the reactor gives; and
//! heat, which leaves only as light from radiators, by the Stefan-Boltzmann law.
//!
//! The model is plain data, the same on every machine:
//!
//! - [`POINTS`] are the mount points of the hull, each [`Mount::Fixed`] (bolted to the frame,
//!   points where the nose points) or [`Mount::Turret`] (turns, bears less).
//! - [`Fitting`] is a made fitting, carried as `Stuff::Fitting` like any stack of one, and its
//!   [`Spec`] says its mass, the power it draws, the heat it makes and sheds, the cargo slots it
//!   opens and the mounts it fits.
//! - [`Budget`] sums the bare hull and its fittings; the workshop shows a fitting's spec before
//!   it is made.
//!
//! Where fittings live: the hold of a ship is a chest prop of [`abstractions_net::chest::HOLD_SLOTS`]
//! slots, its cargo first, then one slot per mount point in the order of [`POINTS`]. A fitting is
//! fitted by moving it into a mount slot of the hold screen, so fittings sync and save as chest
//! slots do. `craft::chest::hold` reads them back.
//!
//! To add a fitting, such as a mining laser or a collector:
//!
//! 1. Append a variant to [`Fitting`] (never insert: it is serialized), name it in
//!    [`Fitting::name`] and list it in [`Fitting::ALL`].
//! 2. Give its [`Spec`] in [`Fitting::spec`], with its numbers in `tune.rs`: the power it draws
//!    and the waste heat it makes while it runs, and the mounts it fits.
//! 3. Add its recipe to `craft::build::catalog_fit`. The workshop then shows its budgets.
//! 4. Its own system reads the fitted ones with `craft::chest::hold::fittings`, and checks
//!    [`Budget::power_left`] and [`Budget::heat_left`] before it runs.
//!
//! The mining laser and the collector are the first that run: `ship::cargo::laser` fires the one and
//! warms the coolant loop of the ship by the budget of what runs, `ship::cargo::collect` runs the other.
//! The beam itself, its spot and the rock it spalls, is in `beam`.

mod beam;
mod budget;
mod point;
mod spec;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_beam;

pub use beam::{boiled, light, reach, spalled, spot, thawed};
pub use budget::{Budget, radiated};
pub use point::{Mount, POINTS, Point};
pub use spec::{Fitting, Spec};
