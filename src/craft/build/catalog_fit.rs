//! Workshop recipes of the ship fittings: a cargo bay of ironstone plate, and radiators whose
//! heat pipes are copper. A hot radiator glows at 1,000 K, so its fins are tungsten from
//! wolframite. The mining laser focuses through a corundum window, sapphire, which bears its heat;
//! the collector is an ironstone boom with a copper winch. What each one spends is shown before
//! it is made, see `craft::fit`.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient};
use super::catalog_arms::ore;
use crate::craft::fit::Fitting;
use crate::craft::matter::{Mineral, Stuff};

/// Returns the recipe `id` called `name`, saying `summary`, of one `fitting` made of `inputs`.
const fn fitting(
    (id, name): (&'static str, &'static str),
    summary: &'static str,
    inputs: &'static [Ingredient],
    fitting: Fitting,
) -> Blueprint {
    Blueprint {
        id,
        name,
        summary,
        category: Category::Base,
        inputs,
        output: BlueprintOutput::Stack {
            stuff: Stuff::Fitting(fitting),
            count: 1,
        },
    }
}

/// The fittings, in the order of [`Fitting::ALL`].
pub(super) const FITS: &[Blueprint] = &[
    fitting(
        ("fit_cargo_bay", "Cargo Bay"),
        "Fits a fixed mount of the ship and opens 16 more slots in its hold. It weighs on the flight.",
        &[ore(Mineral::Ironstone, 32), ore(Mineral::Copper, 4)],
        Fitting::CargoBay,
    ),
    fitting(
        ("fit_radiator", "Radiator"),
        "Sheds heat to space from two faces at 500 K. Fits any mount; its pump draws power.",
        &[ore(Mineral::Copper, 12), ore(Mineral::Ironstone, 8)],
        Fitting::Radiator,
    ),
    fitting(
        ("fit_hot_radiator", "Hot Radiator"),
        "Tungsten fins at 1,000 K shed sixteen times the heat of each square metre at 500 K.",
        &[ore(Mineral::Wolframite, 16), ore(Mineral::Copper, 8)],
        Fitting::HotRadiator,
    ),
    fitting(
        ("fit_mining_laser", "Mining Laser"),
        "Spalls rock where it points, fast up close, less far off. Heats the ship while it fires.",
        &[
            ore(Mineral::Corundum, 4),
            ore(Mineral::Copper, 16),
            ore(Mineral::Quartz, 8),
        ],
        Fitting::MiningLaser,
    ),
    fitting(
        ("fit_collector", "Collector"),
        "Draws loose heaps within 30 m of the ship into its hold, as far as the hold has room.",
        &[ore(Mineral::Ironstone, 16), ore(Mineral::Copper, 6)],
        Fitting::Collector,
    ),
];
