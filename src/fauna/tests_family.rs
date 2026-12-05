//! Tests of the palette family of a planet: the hides of every species of one world share one band
//! of earth hues.

use super::rig::planet;
use crate::life::body::fine::Look;
use crate::life::body::fine::zone::{BAND, Genes, hsv, shown};

/// Degrees of slack on both ends of the band, for the rounding of a colour turned to hue and back.
const SLACK: f32 = 1.0;

/// Display saturation under which a hide is a grey, whose hue means nothing.
const GREY: f32 = 0.03;

#[test]
fn the_hides_of_one_planet_share_one_band_of_hues() {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet of the rig has life");
    let genes: Vec<Genes> = life
        .species
        .iter()
        .map(|species| Genes::of(&Look::of(species)))
        .collect();
    let start = genes.first().expect("the planet has species").family.0;
    let mut hued = 0;
    for (index, genes) in genes.iter().enumerate() {
        assert_eq!(
            genes.family.0, start,
            "species {index} has a band of its own"
        );
        let [hue, sat, _] = hsv(shown(genes.ground));
        if sat < GREY {
            continue;
        }
        hued += 1;
        let into = (hue - start + SLACK).rem_euclid(360.0);
        assert!(
            into <= BAND + 2.0 * SLACK,
            "species {index}: hue {hue} leaves the band from {start}, {BAND} wide"
        );
    }
    assert!(hued > 1, "the planet has {hued} hides with a hue");
}
