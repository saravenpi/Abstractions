//! The slots of the soft sprites: a fixed set of [`SPRITES`], so the sprites never grow past their
//! budget. A new sprite takes a free slot, or the one nearest its end.

use bevy::prelude::*;

use super::material::Sheet;
use super::tune::SPRITES;
use super::{Look, Puff, Trail};

/// One sprite alive, in the frame of the sheet: positions are render positions less the place of the
/// sheet, which follows anchor rebases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    /// Where its middle is.
    pub at: Vec3,
    /// Its velocity in metres per second.
    pub velocity: Vec3,
    /// Its radius in metres now.
    pub radius: f32,
    /// Metres per second its radius grows at first.
    pub grow: f32,
    /// Seconds since it started.
    pub age: f32,
    /// Seconds it lives.
    pub life: f32,
    /// Linear RGB colour.
    pub colour: [f32; 3],
    /// Opacity at its middle at full strength.
    pub alpha: f32,
    /// A point of its ground and the unit up of that ground.
    pub ground: (Vec3, Vec3),
    /// What it is.
    pub look: Look,
}

impl Sprite {
    /// Returns the share of its life spent, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.age / self.life.max(1e-3)).clamp(0.0, 1.0)
    }
}

/// The slots of the sprites, and whether the sheet still shows something.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Soft {
    /// The slots, `None` when free.
    pub sprites: [Option<Sprite>; SPRITES],
    /// True while the sheet is drawn: it is hidden once on the frame after the last sprite ends.
    pub shown: bool,
}

impl Default for Soft {
    /// No sprite, nothing shown.
    fn default() -> Self {
        Self {
            sprites: [None; SPRITES],
            shown: false,
        }
    }
}

/// Returns the slot a new sprite takes: a free one, else the one that spent most of its life.
pub fn claim(sprites: &[Option<Sprite>]) -> usize {
    let mut best = (0, f32::NEG_INFINITY);
    for (slot, sprite) in sprites.iter().enumerate() {
        let score = sprite.map_or(f32::INFINITY, |s| s.share());
        if score > best.1 {
            best = (slot, score);
        }
    }
    best.0
}

/// Returns `look` with its wetness, if it has one, kept between 0 and 1.
fn wetted(look: Look) -> Look {
    match look {
        Look::Laid(wet) => Look::Laid(wet.clamp(0.0, 1.0)),
        Look::Drop(wet) => Look::Drop(wet.clamp(0.0, 1.0)),
        other => other,
    }
}

impl Soft {
    /// Returns the number of sprites alive.
    pub fn live(&self) -> usize {
        self.sprites.iter().flatten().count()
    }

    /// Starts `puff` in a slot, in the frame of a sheet at `origin`.
    pub fn start(&mut self, puff: &Puff, origin: Vec3) {
        let slot = claim(&self.sprites);
        self.sprites[slot] = Some(Sprite {
            at: puff.at - origin,
            velocity: puff.velocity,
            radius: puff.radius.max(0.0),
            grow: puff.grow,
            age: 0.0,
            life: puff.life.max(1e-3),
            colour: puff.colour,
            alpha: puff.alpha.clamp(0.0, 1.0),
            ground: (puff.ground.0 - origin, puff.ground.1.normalize_or(Vec3::Y)),
            look: wetted(puff.look),
        });
    }
}

/// Run condition: some sprite lives, some trail flies, or the sheet still shows the last of them.
pub fn busy(soft: Res<Soft>, trails: Query<(), With<Trail>>) -> bool {
    soft.shown || soft.live() > 0 || !trails.is_empty()
}

/// Starts every puff sent this frame.
pub fn take(
    mut puffs: MessageReader<Puff>,
    mut soft: ResMut<Soft>,
    sheet: Single<&Transform, With<Sheet>>,
) {
    let origin = sheet.translation;
    for puff in puffs.read() {
        soft.start(puff, origin);
    }
}
