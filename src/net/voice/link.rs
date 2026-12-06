//! The link budget of a radio call. The power that reaches a receiver follows the Friis
//! transmission equation, `P_r = P_t G_t G_r (λ / 4πd)²`, and the noise it hears is thermal,
//! `N = k T B` (Boltzmann's constant, the noise temperature of the receiver, the bandwidth of a
//! voice). Their ratio sets how much static covers a voice, and under [`SNR_LOST`] the voice is
//! lost. Two ends that both carry a dish talk in X band through their dishes; any call with a suit
//! goes over UHF, where the suit has its whip.

use std::f64::consts::PI;

use super::tune::{
    BASE_DISH, BASE_UHF, DISH_EFFICIENCY, SHIP_DISH, SHIP_UHF, SNR_CLEAN, SNR_LOST, SUIT_UHF, UHF,
    VOICE_BAND, X_BAND,
};
use crate::audio::talk::tune::STATIC;
use crate::universe::SPEED_OF_LIGHT;

/// Boltzmann's constant in joules per kelvin.
pub const BOLTZMANN: f64 = 1.380_649e-23;

/// What carries a radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kit {
    /// The suit of a player outside a ship: low power, an omni whip.
    Suit,
    /// A ship: a UHF radio for the suits and a dish.
    Ship,
    /// The base: a UHF array on its mast and a large dish.
    Base,
}

/// One radio on one band: watts sent, antenna gain as a ratio, receiver noise in kelvin.
pub type Set = (f64, f64, f64);

/// Returns the gain as a ratio of a dish of `diameter` metres at `wavelength` metres:
/// `η (πD / λ)²`.
pub fn dish_gain(diameter: f64, wavelength: f64) -> f64 {
    DISH_EFFICIENCY * (PI * diameter / wavelength).powi(2)
}

impl Kit {
    /// Returns the UHF radio of the kit.
    fn uhf(self) -> Set {
        match self {
            Kit::Suit => SUIT_UHF,
            Kit::Ship => SHIP_UHF,
            Kit::Base => BASE_UHF,
        }
    }

    /// Returns the dish of the kit in X band, with its gain, or nothing for a suit.
    fn dish(self) -> Option<Set> {
        let (watts, diameter, kelvin) = match self {
            Kit::Suit => return None,
            Kit::Ship => SHIP_DISH,
            Kit::Base => BASE_DISH,
        };
        Some((watts, dish_gain(diameter, SPEED_OF_LIGHT / X_BAND), kelvin))
    }
}

/// Returns the watts `to` receives from `from` over `metres` at `wavelength` metres: the Friis
/// transmission equation.
pub fn friis(from: Set, to: Set, wavelength: f64, metres: f64) -> f64 {
    let spread = wavelength / (4.0 * PI * metres.max(1.0));
    from.0 * from.1 * to.1 * spread * spread
}

/// Returns the thermal noise in watts of a receiver at `kelvin` over `hertz` of band: `k T B`.
pub fn noise(kelvin: f64, hertz: f64) -> f64 {
    BOLTZMANN * kelvin * hertz
}

/// Returns the signal to noise power ratio of a voice sent by `from` to `to` over `metres`: in X
/// band dish to dish when both carry one, else over UHF.
pub fn snr(from: Kit, to: Kit, metres: f64) -> f64 {
    let (send, hear, wavelength) = match (from.dish(), to.dish()) {
        (Some(send), Some(hear)) => (send, hear, SPEED_OF_LIGHT / X_BAND),
        _ => (from.uhf(), to.uhf(), SPEED_OF_LIGHT / UHF),
    };
    friis(send, hear, wavelength, metres) / noise(hear.2, VOICE_BAND)
}

/// Returns the signal to noise ratio of two hops one after the other, a relay sending on what it
/// heard: their noises add.
pub fn relayed(first: f64, second: f64) -> f64 {
    1.0 / (1.0 / first + 1.0 / second)
}

/// Returns the level of the static over a voice at signal to noise ratio `snr`, nothing over
/// [`SNR_CLEAN`] and the whole level at [`SNR_LOST`], or nothing when the voice is lost.
pub fn hiss(snr: f64) -> Option<f32> {
    if snr.is_nan() || snr < SNR_LOST {
        return None;
    }
    let share = (SNR_CLEAN / snr).ln() / (SNR_CLEAN / SNR_LOST).ln();
    Some(STATIC * share.clamp(0.0, 1.0) as f32)
}
