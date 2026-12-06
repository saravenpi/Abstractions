//! The bars of a fitting in the workshop, before it is made: its mass against what a fixed mount
//! bears, the power it draws and the heat it makes or sheds against the reactor of the hull, and
//! the cargo slots a bay opens against the full hold, and how far a laser or a collector reaches.

use abstractions_net::chest::HOLD_CARGO;

use super::sheet::Gauge;
use crate::craft::fit::tune::{COLLECTOR_REACH, FIXED_BEARS, REACTOR};
use crate::craft::fit::{Fitting, reach};
use crate::ui::units::{distance, mass, power};

/// Returns the share from 0 to 1 that `part` is of `whole`.
fn share(part: f32, whole: f32) -> f32 {
    (part.abs() / whole).clamp(0.0, 1.0)
}

/// Returns the bar of how far `fitting` reaches, against the reach of the laser: the range at which
/// the laser spalls no more rock, the radius the collector draws heaps from. Nothing for the rest.
fn reach_bar(fitting: Fitting) -> Option<Gauge> {
    let metres = match fitting {
        Fitting::MiningLaser => reach(),
        Fitting::Collector => COLLECTOR_REACH,
        _ => return None,
    };
    Some(Gauge {
        label: "Reach",
        share: share(metres, reach()),
        value: distance(f64::from(metres)),
    })
}

/// Returns the bars of `fitting`: mass, power and heat, then the cargo of a bay and the reach of a
/// laser or a collector.
pub fn fit_gauges(fitting: Fitting) -> Vec<Gauge> {
    let spec = fitting.spec();
    let net = spec.heat - spec.shed;
    let heat = match net < 0.0 {
        true => format!("{} shed", power(f64::from(net))),
        false => format!("{} made", power(f64::from(net))),
    };
    let mut bars = vec![
        Gauge {
            label: "Mass",
            share: share(spec.mass, FIXED_BEARS),
            value: mass(f64::from(spec.mass)),
        },
        Gauge {
            label: "Power",
            share: share(spec.power, REACTOR),
            value: format!("{} drawn", power(f64::from(spec.power))),
        },
        Gauge {
            label: "Heat",
            share: share(net, REACTOR),
            value: heat,
        },
    ];
    bars.extend((spec.cargo > 0).then(|| Gauge {
        label: "Cargo",
        share: spec.cargo as f32 / HOLD_CARGO as f32,
        value: format!("{} slots", spec.cargo),
    }));
    bars.extend(reach_bar(fitting));
    bars
}
