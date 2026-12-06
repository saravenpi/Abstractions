//! The bars of a fitting in the workshop, before it is made: its mass against what a fixed mount
//! bears, the power it draws and the heat it makes or sheds against the reactor of the hull, and
//! the cargo slots a bay opens against the full hold.

use abstractions_net::chest::HOLD_CARGO;

use super::sheet::Gauge;
use crate::craft::fit::Fitting;
use crate::craft::fit::tune::{FIXED_BEARS, REACTOR};
use crate::ui::units::{mass, power};

/// Returns the share from 0 to 1 that `part` is of `whole`.
fn share(part: f32, whole: f32) -> f32 {
    (part.abs() / whole).clamp(0.0, 1.0)
}

/// Returns the bars of `fitting`: mass, power and heat, then the cargo of a bay.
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
    bars
}
