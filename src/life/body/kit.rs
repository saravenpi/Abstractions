//! The kit a body is assembled with: parts placed parents first, mirrored pairs, chains and features.

pub(super) mod seat;

use bevy::math::Vec3;

use self::seat::seated;
use super::frame::mirror;
use super::sink::{limb, root, sink};
use super::{Body, Chain, Feature, FeatureKind, Locomotion, Part, PartKind};
use crate::life::Guild;

/// Most parts in one body, so that every individual stays cheap to draw and to move: room for a
/// four-legged body on three-bone legs (12 parts) with its neck, head, tail and features. Each part
/// is one bit of the `u64` masks of the hide and one joint of its skin, far under the 256 joints of
/// Bevy 0.20.
pub const MAX_PARTS: usize = 32;

/// Returns true when `part` grows from `host` as a limb from the body: a limb of another kind than its
/// host, legs aside.
fn grows(part: &Part, host: &Part) -> bool {
    limb(part.kind) && part.kind != PartKind::Thigh && part.kind != host.kind
}

/// A body under construction.
#[derive(Debug, Clone, PartialEq)]
pub struct Kit {
    /// The body so far.
    pub body: Body,
    /// Most parts this body may hold.
    pub cap: usize,
    /// How the species eats, which shapes the skull its head parts are seated in.
    pub guild: Guild,
}

impl Kit {
    /// Returns an empty kit that holds at most `cap` parts, for a species that eats as `guild`.
    pub fn new(cap: usize, guild: Guild) -> Self {
        let body = Body {
            parts: Vec::new(),
            legs: Vec::new(),
            spine: None,
            neck: None,
            tail: None,
            tentacles: Vec::new(),
            wings: None,
            locomotion: Locomotion::Walk,
            length: 0.0,
            height: 0.0,
            features: Vec::new(),
            masses: Vec::new(),
            focal: None,
            trunk: None,
        };
        Self { body, cap, guild }
    }

    /// Returns whether `count` more parts fit under the cap.
    pub fn fits(&self, count: usize) -> bool {
        self.body.parts.len() + count <= self.cap
    }

    /// Returns where the socket of `part` lies under `parent`. The root of a neck, tail, wing or fin
    /// grown from a part of another kind is sunk inside that part by its own radius; legs sink their
    /// hips before they are posed, in `leg`. Anything else is seated in the part as it is drawn, so it
    /// never hangs beside it. A part that grew is seated again from where it was.
    pub fn socket(&self, parent: Option<u8>, part: &Part) -> Vec3 {
        match parent.and_then(|p| self.body.parts.get(usize::from(p))) {
            Some(host) if grows(part, host) => sink(host, part.socket, root(part)),
            Some(host) if !limb(part.kind) => seated(host, part, self.guild, false),
            _ => part.socket,
        }
    }

    /// Adds `part` under `parent`, its socket joined to it, and returns its index.
    pub fn add(&mut self, parent: Option<u8>, part: Part) -> u8 {
        let index = self.body.parts.len() as u8;
        let socket = self.socket(parent, &part);
        self.body.parts.push(Part {
            parent,
            socket,
            ..part
        });
        index
    }

    /// Adds `right`, a part on the right side, and its mirrored twin on the left under `parents`
    /// (left parent, right parent). The right one is joined to its parent once, where its mirror
    /// image holds too, and the left one is its exact mirror image: seating the twin again from the
    /// mirrored place could move it, since a socket that just holds may read as a hair too shallow
    /// there. It is put on its side before it is seated: how deep a part must hold depends on what it
    /// is, and a fan on the midline is a sail, which holds by its thickness and not by its length.
    /// Returns the indices, left first.
    pub fn pair(&mut self, parents: [u8; 2], right: Part) -> [u8; 2] {
        let right = Part { side: 1, ..right };
        let socket = match self.body.parts.get(usize::from(parents[1])) {
            Some(host) if !limb(right.kind) => seated(host, &right, self.guild, true),
            _ => self.socket(Some(parents[1]), &right),
        };
        let right = Part {
            socket,
            parent: Some(parents[1]),
            ..right
        };
        let twin = Part {
            parent: Some(parents[0]),
            ..mirror(right)
        };
        let left = self.body.parts.len() as u8;
        self.body.parts.extend([twin, right]);
        [left, left + 1]
    }

    /// Adds `links` as a chain under `parent`, or as the root for none, each link the child of the one
    /// before, and returns it.
    ///
    /// Every link hangs, so `lengths[i]` is the socket distance of link `i + 1` and the last entry is the
    /// length of the last link.
    pub fn chain(&mut self, parent: Option<u8>, links: &[Part], limit: f32) -> Chain {
        let mut parts = Vec::with_capacity(links.len());
        let mut above = parent;
        for link in links {
            let index = self.add(above, *link);
            parts.push(index);
            above = Some(index);
        }
        let mut lengths: Vec<f32> = links.iter().skip(1).map(|l| l.socket.length()).collect();
        lengths.extend(links.last().map(|l| l.size.y));
        Chain {
            parts,
            lengths,
            limit,
        }
    }

    /// Lists a feature of `kind` with `size` in metres, made of `tissue`.
    pub fn feature(&mut self, kind: FeatureKind, size: f32, tissue: u8) {
        self.body.features.push(Feature { kind, size, tissue });
    }
}
