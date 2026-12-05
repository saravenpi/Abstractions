//! The outlines of a face, read along the head from 0 at the nose to 1 at the back of the skull: its
//! crown and its chin seen from the side, its width seen from above, its mouth line, and how square
//! its sections are. Each outline is a plain line from the muzzle to the cranium with the masses of
//! the skull blended on as smooth bumps, as a distance field blends its primitives with a smooth
//! minimum (Inigo Quilez, <https://iquilezles.org/articles/raymarchingdf>): the brow ridge over the
//! eye, the vault of the cranium, the cheekbones behind the eye, the angle of the lower jaw under
//! the ear and the flare of the nostrils at the tip.

use super::face::Face;
use super::tune::{
    BROW_AT, BROW_SPAN, DROP, FLARE_SPAN, HINGE, HINGE_LAST, LIP, LIP_END, NAPE, NAPE_LOW, RISE,
    RISE_LAST, STOP, VAULT_AT, VAULT_SPAN, ZYGOMA_AT, ZYGOMA_SPAN,
};
use crate::life::body::fine::math::{ease, lerp};

/// Returns a smooth bump 1 high at `x` 0 that falls to 0 at `x` -1 and 1 and stays 0 beyond.
fn bell(x: f32) -> f32 {
    let x = x.clamp(-1.0, 1.0);
    (1.0 - x * x).powi(2)
}

impl Face {
    /// Returns the share along the head at which the lower jaw hinges, behind the eye: there the
    /// jaw is deepest and the cheekbones widest.
    pub fn hinge(&self) -> f32 {
        (self.muzzle + HINGE).min(HINGE_LAST)
    }

    /// Returns the height of the upper outline of the head at the share `t` of its length: the
    /// bridge of the nose, the stop, the brow ridge over the eye, and the vault of the cranium
    /// that rounds down to the back of the skull.
    pub fn crown(&self, t: f32) -> f32 {
        let relief = self.relief;
        let reach = (self.muzzle + RISE).min(RISE_LAST);
        let nose = DROP + self.tip[1];
        let top = 1.0 - relief.brow;
        let line = lerp(nose, top, (t / reach).clamp(0.0, 1.0));
        let dip = match t < self.muzzle {
            true => (t / self.muzzle).max(0.0).powf(1.5),
            false => 1.0 - ease((t - self.muzzle) / (reach - self.muzzle)),
        };
        let brow = self.muzzle + BROW_AT;
        let vault = lerp(brow, 1.0, VAULT_AT);
        let ridge = relief.brow * bell((t - brow) / BROW_SPAN);
        let dome = relief.vault * bell((t - vault) / (VAULT_SPAN * (1.0 - brow)).max(1e-3));
        line - self.stop * STOP * (1.0 - nose) * dip + ridge + dome
    }

    /// Returns the height of the lower outline of the head at the share `t` of its length: the
    /// chin, the jaw down to its angle under the hinge, and the throat behind it. A sharp angle
    /// rises over a short run behind the hinge, the hind edge of the jaw under the ear.
    pub fn chin(&self, t: f32) -> f32 {
        let (angle, nose) = (self.hinge(), DROP - self.tip[1]);
        let ramus = (self.relief.gonion * (1.0 - angle)).max(1e-3);
        match t < angle {
            true => lerp(nose, -1.0, (t / angle).max(0.0).powf(self.relief.jowl)),
            false => lerp(-1.0, NAPE_LOW, ease((t - angle) / ramus)),
        }
    }

    /// Returns the height of the mouth line at the share `t` of the length of the head: from under
    /// the nose back to under the hinge of the jaw.
    pub fn lips(&self, t: f32) -> f32 {
        let from = DROP - LIP * self.tip[1];
        lerp(from, LIP_END, (t / self.hinge()).clamp(0.0, 1.0))
    }

    /// Returns the half width of the head at the share `t` of its length, over its half extent: the
    /// tip of the muzzle swollen by its nostrils, the flare of the cheekbones behind the eye, which
    /// stand out of the narrower muzzle and nape, and the nape.
    pub fn wide(&self, t: f32) -> f32 {
        let arch = self.hinge();
        let from = 0.5 * self.muzzle;
        let wedge = (t / arch).clamp(0.0, 1.0);
        let grown = lerp(wedge, ease((t - from) / (arch - from)), self.cheek);
        let back = 1.0 - NAPE * ease((t - arch) / (1.0 - arch));
        let plain = lerp(self.tip[0], 1.0, grown) * back;
        let cheek = bell((t - lerp(self.muzzle, arch, ZYGOMA_AT)) / ZYGOMA_SPAN);
        let nostrils = 1.0 + self.relief.flare * bell(t / FLARE_SPAN);
        plain * (1.0 - self.relief.zygoma * (1.0 - cheek)) * nostrils
    }

    /// Returns how square the sections of the head are at the share `t` of its length, 2 being
    /// round: from the section of the tip of the muzzle to that of the cranium behind the eye.
    pub fn power(&self, t: f32) -> f32 {
        let blend = ease(t / self.muzzle.max(1e-3));
        lerp(self.relief.square, self.shape.power, blend)
    }
}
