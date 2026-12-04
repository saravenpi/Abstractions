//! The models of the armour pieces, as tables of plain pieces. Every other item draws a model of
//! `crate::craft::model`.

mod armor;

pub(super) use armor::armor_tris;

/// Returns `base` made lighter: each channel times `gain` plus `lift`, at most 1.
fn lit(base: [f32; 3], gain: f32, lift: f32) -> [f32; 3] {
    base.map(|c| (c * gain + lift).min(1.0))
}
