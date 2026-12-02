//! The guns that burn no powder, and the reloads of the guns past the rifle and the flintlock: a bow
//! loosed and nocked, a charge beam fired and charged, a launcher fired and fed, a carbine and its
//! magazine, a shotgun broken open. Each is a transient that says what moved, a body that says how
//! heavy it is, and a detail a few milliseconds off, so the transients never stack.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{struck, thump};
use crate::audio::cues::sounds::{deep, noise, tone};

/// A bow loosed: the string slaps home on a low note, its octave rings over it, the limbs snap and
/// the arrow hisses away. No powder, so nothing carries far.
pub fn twang(out: &mut Layers, _matter: Matter) {
    out.add(tone(190.0, 160.0, 0.26, 0.0, 0.32));
    out.add(struck(380.0, 0.12, 0.0, 0.14));
    out.add(noise(2400.0, 0.03, 0.001, 0.0, 0.22));
    out.add(noise(1100.0, 0.22, 0.04, 0.02, 0.1));
}

/// An arrow drawn from the quiver and nocked: the fletching rustles out, the shaft taps the riser and
/// the nock clicks onto the string.
pub fn nock(out: &mut Layers, _matter: Matter) {
    out.add(noise(3200.0, 0.18, 0.03, 0.0, 0.1));
    out.add(struck(900.0, 0.03, 0.22, 0.18));
    out.add(noise(2600.0, 0.012, 0.0005, 0.32, 0.16));
}

/// A charge beam fired: the crack of the discharge, a zap that falls, the hum of the emitter under
/// it, and the crackle of the air it ionised.
pub fn zap(out: &mut Layers, _matter: Matter) {
    out.add(noise(5200.0, 0.02, 0.0005, 0.0, 0.26));
    out.add(tone(2400.0, 300.0, 0.18, 0.003, 0.2));
    out.add(deep(tone(120.0, 108.0, 0.35, 0.0, 0.3)));
    out.add(noise(3800.0, 0.3, 0.02, 0.03, 0.07));
}

/// A cell seated in a charge beam: the latch knocks shut and the emitter whines up as it charges.
pub fn cell(out: &mut Layers, _matter: Matter) {
    out.add(noise(2800.0, 0.015, 0.0005, 0.0, 0.18));
    out.add(struck(1400.0, 0.04, 0.0, 0.14));
    out.add(deep(tone(300.0, 1800.0, 0.5, 0.06, 0.08)));
}

/// A launcher fired: a deep hollow thoomp of the gas, the pop of the open tube, the hiss of the
/// gas and the shell rushing out of it.
pub fn tube(out: &mut Layers, _matter: Matter) {
    out.add(thump(85.0, 45.0, 0.3, 0.0, 0.7));
    out.add(deep(tone(320.0, 180.0, 0.08, 0.004, 0.3)));
    out.add(noise(900.0, 0.35, 0.02, 0.01, 0.14));
    out.add(noise(500.0, 0.4, 0.08, 0.05, 0.09));
}

/// A shell slid down a launcher: the scrape of it down the tube, the thunk as it seats and the
/// latch over it.
pub fn slide(out: &mut Layers, _matter: Matter) {
    out.add(noise(700.0, 0.3, 0.06, 0.0, 0.12));
    out.add(deep(tone(180.0, 120.0, 0.08, 0.3, 0.4)));
    out.add(struck(1600.0, 0.03, 0.38, 0.18));
}

/// A magazine swapped in a carbine: the release clicks, the empty scrapes out, the full one knocks
/// and is slapped home, and the handle is racked.
pub fn magazine(out: &mut Layers, _matter: Matter) {
    out.add(noise(2600.0, 0.012, 0.0005, 0.0, 0.2));
    out.add(noise(1500.0, 0.08, 0.01, 0.03, 0.1));
    out.add(tone(600.0, 450.0, 0.04, 0.3, 0.18));
    out.add(noise(1800.0, 0.02, 0.0008, 0.3, 0.24));
    out.add(noise(2400.0, 0.025, 0.0008, 0.5, 0.2));
}

/// A shotgun broken open: the clack of the action, the hinge, and the two spent hulls that pop out
/// and ring as they fall.
pub fn breech(out: &mut Layers, _matter: Matter) {
    out.add(noise(2000.0, 0.03, 0.001, 0.0, 0.24));
    out.add(tone(500.0, 380.0, 0.05, 0.0, 0.16));
    out.add(struck(2200.0, 0.04, 0.15, 0.12));
    out.add(struck(2500.0, 0.04, 0.2, 0.1));
}
