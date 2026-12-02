//! The jolt: how an animal shows a blow by its weight and its direction, laid over its brace. A light
//! blow flinches it, a heavy one staggers it back on its legs, a crushing one buckles it to the
//! ground and it rises again. The body moves about its hips, so the feet stay planted and the legs
//! bend, as the brace moves it. A blow during a jolt starts the next one from where the body stands
//! and fades the old offsets out under it, so the body never snaps back between two blows.

use bevy::math::Vec2;

use super::brace::Brace;
use super::tune::{JOLT, JOLT_BLEND, SHOCK};

/// How hard an animal was struck, from the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shock {
    /// A light blow.
    Flinch,
    /// A heavy blow or a broken guard.
    Stagger,
    /// A crushing blow: the legs buckle.
    Down,
}

/// A jolt under way in the motion of an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jolt {
    /// How hard the blow was.
    pub shock: Shock,
    /// Unit direction of the push in the frame of the heading: `x` to the right, `y` ahead.
    pub push: Vec2,
    /// Seconds since the blow.
    pub age: f32,
    /// The offsets of the jolt this one took the place of, as [`Jolt::offset`] gave them then,
    /// faded out as this one builds: zero for a jolt of a still body.
    pub from: [f32; 5],
}

impl Jolt {
    /// Returns a jolt of `shock` pushed along `push`, just begun.
    pub fn new(shock: Shock, push: Vec2) -> Self {
        Self {
            shock,
            push: push.normalize_or_zero(),
            age: 0.0,
            from: [0.0; 5],
        }
    }

    /// Returns a jolt of `shock` pushed along `push` that takes the place of this one, from the
    /// offsets the body shows now.
    pub fn then(&self, shock: Shock, push: Vec2) -> Self {
        Self {
            from: self.offset(),
            ..Self::new(shock, push)
        }
    }

    /// Returns this jolt `dt` seconds older, or nothing once it is over.
    pub fn aged(self, dt: f32) -> Option<Self> {
        let age = self.age + dt;
        let over = age >= SHOCK[self.shock as usize].iter().sum::<f32>();
        (!over).then_some(Self { age, ..self })
    }

    /// Returns how far in it is, 0 to 1: eased in, held, eased out to nothing.
    pub fn depth(&self) -> f32 {
        let [rise, hold, fall] = SHOCK[self.shock as usize];
        let ease = |k: f32| {
            let k = k.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        match self.age {
            t if t < rise => ease(t / rise.max(f32::EPSILON)),
            t if t < rise + hold => 1.0,
            t => ease(1.0 - (t - rise - hold) / fall.max(f32::EPSILON)),
        }
    }

    /// Returns what this jolt adds to the brace now: the drop of the hips, the weight thrown back
    /// as a share of the hip height, the pitch, the turn and the neck. Its own at its depth, and what
    /// is left of the jolt it took the place of.
    pub fn offset(&self) -> [f32; 5] {
        let [drop, shift, pitch, yaw, neck] = JOLT[self.shock as usize];
        let (d, (x, y)) = (self.depth(), (self.push.x, self.push.y));
        let own = [
            drop * d,
            -shift * y * d,
            -pitch * y * d,
            -yaw * x * d,
            neck * d,
        ];
        let k = (self.age / JOLT_BLEND).clamp(0.0, 1.0);
        let left = 1.0 - k * k * (3.0 - 2.0 * k);
        std::array::from_fn(|i| own[i] + self.from[i] * left)
    }

    /// Returns `brace` of a body of hip height `height` with this jolt added: the hips dropped, the
    /// weight thrown back along the push, the body pitched and turned away from it, the neck
    /// snapped back.
    pub fn over(&self, brace: Brace, height: f32) -> Brace {
        let [drop, shift, pitch, yaw, neck] = self.offset();
        Brace {
            drop: brace.drop + drop,
            shift: brace.shift + shift * height,
            pitch: brace.pitch + pitch,
            yaw: brace.yaw + yaw,
            neck: brace.neck + neck,
            ..brace
        }
    }
}
