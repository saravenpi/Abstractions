//! 3D geometric models for tools, minerals, wood, powders, ammunition, chests, torches, and tissues.
//! A tool is built from its look; every other model is a table of pieces in a submodule.

mod armor;
mod stock;
mod supply;
mod tissue;

use bevy::prelude::*;

use super::models::ItemPreview;
use super::models_long::long_head;
use crate::craft::build::{Figure, Look, Tint};
use crate::craft::gun::mesh::{Tri, gun_tris, push_box, push_prism};
use armor::armor_tris;
use stock::{mineral_tris, wood_tris};
use supply::supply_tris;
use tissue::tissue_tris;

/// Maps [`Tint`] to linear RGB reflectance for tool geometry.
fn tint_rgb(tint: Tint) -> [f32; 3] {
    match tint {
        Tint::Stone => [0.76, 0.77, 0.80],
        Tint::Bone => [0.85, 0.81, 0.70],
        Tint::Horn => [0.36, 0.30, 0.25],
        Tint::Wood => [0.40, 0.23, 0.11],
    }
}

/// Returns `base` made lighter: each channel times `gain` plus `lift`, at most 1.
fn lit(base: [f32; 3], gain: f32, lift: f32) -> [f32; 3] {
    base.map(|c| (c * gain + lift).min(1.0))
}

/// Appends to `out` the head of `figure` on a shaft ending at `b`, in `head` colour.
fn head_tris(out: &mut Vec<Tri>, figure: Figure, b: Vec3, head: [f32; 3]) {
    match figure {
        Figure::Knife | Figure::Blade => {
            let tip = b + Vec3::new(0.16, 0.14, 0.0);
            push_prism(out, [b, tip], (0.055, 0.008), 4, head);
        }
        Figure::Axe => {
            let edge = b + Vec3::new(0.15, -0.12, 0.0);
            push_prism(
                out,
                [b - Vec3::new(0.03, 0.03, 0.0), edge],
                (0.05, 0.13),
                4,
                head,
            );
        }
        Figure::Spear | Figure::Javelin => {
            let tip = b + Vec3::new(0.22, 0.19, 0.0);
            push_prism(out, [b, tip], (0.055, 0.004), 6, head);
        }
        Figure::Hammer | Figure::Club => {
            let half = Vec3::new(0.09, 0.07, 0.07);
            push_box(out, b - half, b + half, head);
        }
        long => long_head(out, long, b, head),
    }
}

/// Builds a 3D crafted tool from its silhouette [`Look`].
fn tool_tris(look: Look) -> Vec<Tri> {
    let mut out = Vec::with_capacity(64);
    let shaft = tint_rgb(look.shaft);
    let head = tint_rgb(look.head);
    let len = 0.28 + 0.08 * f32::from(look.length);
    let a = Vec3::new(-len * 0.45, -len * 0.35, 0.0);
    let b = Vec3::new(len * 0.40, len * 0.38, 0.0);
    push_prism(&mut out, [a, b], (0.032, 0.028), 8, shaft);
    head_tris(&mut out, look.figure.unwrap_or(Figure::Knife), b, head);
    out
}

/// Dispatches 3D preview triangles for `item`.
pub(super) fn build_tris(item: ItemPreview) -> Vec<Tri> {
    match item {
        ItemPreview::Tool(look) => tool_tris(look),
        ItemPreview::Gun(kind, barrel) => gun_tris(kind, barrel),
        ItemPreview::Mineral(m) => mineral_tris(m),
        ItemPreview::Wood(w) => wood_tris(w),
        ItemPreview::Tissue(c) => tissue_tris(c),
        ItemPreview::Armor {
            slot,
            mineral,
            shielded,
        } => armor_tris(slot, mineral, shielded),
        other => supply_tris(other),
    }
}
