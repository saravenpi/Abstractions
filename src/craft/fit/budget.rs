//! The budgets of a fitted ship: the mass its fittings add, the power its reactor gives against
//! what they draw, the heat made against what its radiators shed, and the cargo slots it has.

use abstractions_net::chest::HOLD_CARGO;

use super::spec::{Fitting, Spec};
use super::tune::{BASE_CARGO, EMISSIVITY, FACES, HULL_HEAT, HULL_RADIATOR, REACTOR, SIGMA};

/// Returns the watts one face of `area` square metres at `temperature` kelvin radiates as a black
/// body, by the Stefan-Boltzmann law: about 3.5 kW per square metre at 500 K and 57 kW at 1,000 K.
pub fn radiated(area: f32, temperature: f32) -> f32 {
    SIGMA * area * temperature.powi(4)
}

/// The sums of a ship and its fittings, at full use of every fitting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    /// Mass of the fittings in kilograms, the hull aside.
    pub mass: f32,
    /// Electric power given in watts: the reactor of the hull and any fitting that gives power.
    pub supply: f32,
    /// Electric power the fittings draw in watts.
    pub draw: f32,
    /// Waste heat made in watts: the hull's own and the fittings'.
    pub heat: f32,
    /// Heat radiated to space in watts: the skin radiator of the hull and the fitted radiators.
    pub shed: f32,
    /// Cargo slots of the hold.
    pub cargo: usize,
}

impl Budget {
    /// Returns the budget of the bare hull: its reactor, its own heat, its skin radiator and
    /// the cargo of its hold.
    pub fn bare() -> Self {
        let (area, temperature) = HULL_RADIATOR;
        Self {
            mass: 0.0,
            supply: REACTOR,
            draw: 0.0,
            heat: HULL_HEAT,
            shed: FACES * EMISSIVITY * radiated(area, temperature),
            cargo: BASE_CARGO,
        }
    }

    /// Returns this budget with one more fitting of `spec`.
    pub fn with(self, spec: Spec) -> Self {
        Self {
            mass: self.mass + spec.mass,
            supply: self.supply + (-spec.power).max(0.0),
            draw: self.draw + spec.power.max(0.0),
            heat: self.heat + spec.heat,
            shed: self.shed + spec.shed,
            cargo: (self.cargo + spec.cargo).min(HOLD_CARGO),
        }
    }

    /// Returns the budget of the bare hull carrying `fittings`.
    pub fn of(fittings: impl IntoIterator<Item = Fitting>) -> Self {
        fittings
            .into_iter()
            .fold(Self::bare(), |budget, fitting| budget.with(fitting.spec()))
    }

    /// Returns the power left in watts, negative when the fittings draw more than is given.
    pub fn power_left(&self) -> f32 {
        self.supply - self.draw
    }

    /// Returns the heat the radiators could still shed in watts, negative when the ship heats up.
    pub fn heat_left(&self) -> f32 {
        self.shed - self.heat
    }
}
