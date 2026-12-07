//! Tests of the words of the mining laser on the readout: every reading fits the widest row the
//! readout bears, "66.7 x light speed warp", and a beam on the sea says what the sea does to it.

use bevy::prelude::*;

use super::beam::words;
use crate::ship::cargo::laser::{Beam, Laser, Lens, Rig};
use crate::world::Liquid;

/// Characters of the widest row of the readout, see `tests_icons`.
const WIDEST: usize = "66.7 x light speed warp".len();

/// Returns a laser firing three lasers, its beam 2,690 m long on `sea`, mining `rate` kg/s.
fn fired(sea: Option<Liquid>, rate: f32) -> Laser {
    let beam = Beam {
        from: Vec3::ZERO,
        to: Vec3::new(0.0, 0.0, -2_690.0),
        ground: None,
        sea,
    };
    Laser {
        firing: true,
        lens: Lens {
            beam: Some(beam),
            rate,
            working: 0.0,
        },
        ..Laser::default()
    }
}

/// Returns a rig of three lasers that warms its loop by `firing` watts.
fn rig(firing: f32) -> Rig {
    Rig {
        lasers: 3,
        firing,
        ..Rig::default()
    }
}

/// A beam on water boils it off; on another liquid the sea takes the beam.
#[test]
fn the_sea_boils_or_takes_the_beam() {
    let molten = Liquid {
        glow: 1.0,
        ..Liquid::WATER
    };
    let water = words(&fired(Some(Liquid::WATER), 0.005), &rig(1.0));
    assert_eq!(water.as_deref(), Some("boils 0.3 kg/min sea"));
    let lava = words(&fired(Some(molten), 0.0), &rig(1.0));
    assert_eq!(lava.as_deref(), Some("the sea takes the beam"));
}

/// Every reading, firing or not, cut out, short of power or on ground that stays whole, fits.
#[test]
fn every_laser_reading_fits_the_row() {
    let hot = rig(900_000.0);
    let short = Rig {
        short: 999_000.0,
        ..hot
    };
    let still = |cut, warm| Laser {
        cut,
        warm,
        ..Laser::default()
    };
    let held = Laser {
        held: Some("kept"),
        ..fired(None, 0.1)
    };
    let said = [
        words(&fired(None, 0.27), &hot),
        words(&fired(None, 0.27), &rig(1.0)),
        words(&fired(None, 0.0), &hot),
        words(&still(true, 15.0), &hot),
        words(&still(false, 0.0), &short),
        words(&held, &hot),
        words(&still(false, 14.0), &hot),
    ];
    for reading in said.into_iter().flatten() {
        assert!(reading.chars().count() <= WIDEST, "{reading}");
    }
}
