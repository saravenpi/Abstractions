//! Species tuning from mass: heavy bodies lumber on slow, well damped springs, small ones twitch.

use super::gait::ramp;
use super::spring::Spring;
use crate::life::body::Body;

/// Mass of one cubic metre of body, in kilograms, times the share of its box an ellipsoid fills.
pub const DENSITY: f32 = 1000.0 * std::f32::consts::FRAC_PI_6;

/// Share of its rest distance a neck drawn back a full radian brings its tip nearer its root.
pub const DRAW_IN: f32 = 0.35;

/// Distance a neck thrown out all the way reaches for, in lengths of the neck: past its reach, so it
/// straightens.
pub const THROW: f32 = 1.2;

/// Drop of the way a neck is thrown out, in metres per metre ahead: a little down, toward the target.
pub const THROW_DIP: f32 = 0.25;

/// Share by which one breath may be shorter or longer than the resting rate, drawn at each breath.
pub const BREATH_JITTER: f32 = 0.12;

/// Breath rate at full effort over the resting rate: a body that just ran or fought pants.
pub const PANT: f32 = 2.5;

/// Seconds the effort of a body takes to rise to a run or an alarm.
pub const EFFORT_RISE: f32 = 1.5;

/// Seconds the effort of a body takes to fall back once it rests: its breath slows over them.
pub const RECOVER: f32 = 20.0;

/// Weight shifts per second of a standing body, each individual a little faster or slower.
pub const SHIFT_RATE: f32 = 0.13;

/// How a species moves, from its mass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tune {
    /// Mass in kilograms.
    pub mass: f32,
    /// Natural frequency of the root in hertz.
    pub f: f32,
    /// Damping of the root.
    pub zeta: f32,
}

impl Tune {
    /// Returns the tuning of a body of `mass` kilograms: 3 Hz and 0.55 at 1 kg, 0.9 Hz and 0.85 at a tonne.
    pub fn of_mass(mass: f32) -> Self {
        let mass = mass.max(1e-4);
        Self {
            mass,
            f: (3.0 * mass.powf(-0.17)).clamp(0.5, 8.0),
            zeta: (0.55 + 0.1 * mass.log10()).clamp(0.35, 0.95),
        }
    }

    /// Returns the tuning of `body`, its mass estimated from the volume of its parts.
    pub fn of_body(body: &Body) -> Self {
        let volume: f32 = body
            .parts
            .iter()
            .map(|p| p.size.x * p.size.y * p.size.z)
            .sum();
        let mass = match volume > 0.0 {
            true => DENSITY * volume,
            false => DENSITY * body.length.max(0.05).powi(3),
        };
        Self::of_mass(mass)
    }

    /// Returns the spring the root velocity follows its drive through.
    pub fn root(&self) -> Spring {
        Spring::new(self.f, self.zeta, 0.0)
    }

    /// Returns the spring of the heading: a little quicker than the root.
    pub fn heading(&self) -> Spring {
        Spring::new(1.3 * self.f, self.zeta.max(0.6), 0.0)
    }

    /// Returns the spring that holds the body over its feet: quick and nearly critical.
    pub fn body(&self) -> Spring {
        Spring::new(2.0 * self.f, self.zeta.max(0.8), 0.0)
    }

    /// Returns the breathing rate in hertz, which falls with mass as `mass^-0.26`.
    pub fn breath(&self) -> f32 {
        (0.75 * self.mass.powf(-0.26)).clamp(0.1, 3.0)
    }

    /// Returns how heavy the body treads, 0 at [`HEFT`]`[0]` kilograms or less to 1 at [`HEFT`]`[1]` or
    /// more, on a log scale: how deep its body drops on each footfall.
    pub fn heft(&self) -> f32 {
        ramp(HEFT[0].log10(), HEFT[1].log10(), self.mass.log10())
    }

    /// Returns how far the body is from ever leaving the ground, 0 at [`LUMBER`]`[0]` kilograms or less
    /// to 1 at [`LUMBER`]`[1]` or more, on a log scale: a body that lumbers never gallops.
    pub fn lumber(&self) -> f32 {
        ramp(LUMBER[0].log10(), LUMBER[1].log10(), self.mass.log10())
    }
}

/// Hip heights per second a body lowers at onto the reach of its legs once its feet were set down
/// anew: when it comes near and its sketched feet turn into planted ones, or when the ground under
/// them is drawn again at another level. Its legs stretch for those few frames instead of the body
/// dropping at once.
pub const EASE: f32 = 1.0;

/// Seconds a jolt builds, holds and lets go, in the order of `Shock`: flinch, stagger, down. A
/// victim snaps into its hit pose at once and holds it, as God of War holds the first frame of a
/// hit (https://blog.playstation.com/?p=370399).
pub const SHOCK: [[f32; 3]; 3] = [[0.04, 0.04, 0.2], [0.06, 0.15, 0.45], [0.25, 0.6, 0.8]];

/// Seconds over which the offsets of a jolt cut short by another fade out under the new one.
pub const JOLT_BLEND: f32 = 0.1;

/// How far a jolt moves the body at its deepest, in the order of `Shock`: drop of the hips as a
/// share of the hip height, weight thrown back as a share of it, pitch, turn and neck in radians.
pub const JOLT: [[f32; 5]; 3] = [
    [0.04, 0.08, 0.12, 0.15, 0.25],
    [0.12, 0.2, 0.25, 0.3, 0.45],
    [0.45, 0.25, 0.35, 0.2, 0.6],
];

/// Kilograms over which a body treads heavily, from none at the first to full at the second: under 50 kg
/// a footfall is not felt, and an elephant of several tonnes sinks on every step.
pub const HEFT: [f32; 2] = [50.0, 4000.0];

/// Kilograms over which a body stops galloping, from the first to the second. Elephants never leave the
/// ground: they keep two feet down even at their fastest and stiffen their walk into an amble.
pub const LUMBER: [f32; 2] = [1000.0, 4000.0];

/// Hip heights a body of full [`Tune::heft`] sinks at each footfall, as its leg takes its weight and
/// the spring that holds it over its feet brings it back.
pub const THUD: f32 = 0.035;

/// Hip heights from its rest point past which a foot is lost: the body was moved under it, by a
/// teleport, a network correction or a cave wall, and it is set down under the hip at once instead of
/// swinging across the ground.
pub const LOST: f32 = 1.5;

/// Share of a stride the duty factor of a body that lumbers stays above: two feet down at all times.
pub const LUMBER_DUTY: f32 = 0.55;

/// Kilograms from which an animal's footfalls are told as [`super::footfall::Footfall`] messages: a
/// lighter step makes no sound worth playing.
pub const FOOTFALL_KG: f32 = 50.0;

/// Share of its rest offset from the midline a foot may land in toward the midline, never less than its
/// shin's width: no foot steps under the body or across another.
pub const HUG: f32 = 0.5;

/// Room between two feet one behind the other on the same side, over the sum of their shin radii.
pub const GAP: f32 = 1.5;

/// Least travel of a foot through its stance on a body of more than four legs, over the spacing of
/// its ranks, unitless: a gap wider than the spacing never stops it walking.
pub const ROOM: f32 = 0.25;

/// How far out a knee bends for each unit it bends forward or back, so it clears the belly. Where the
/// knees of two legs of one side would still meet, the later one swings further out of the way (see
/// [`super::clear`]), so the legs keep this splay at rest and lie close to the body once it has fallen.
pub const SPLAY: f32 = 0.15;

/// Hip heights a foot travels through its stance at most: a stance stays inside the reach a foot
/// steps at once from, 0.6 hip heights each way of its rest point, with room for the outer feet of a
/// turn, which travel further. A foot that reached it would lift out of step with its neighbours.
pub const STANCE: f32 = 0.8;

/// Hip heights under which the hips of two neighbouring legs of one side lie, along the body, for the
/// legs of each side to step together. A stance carries a foot about one hip height, so the hind foot
/// of a shorter body would reach the fore foot every stride: such a body paces, as camels and giraffes
/// do, and the two legs of a side swing side by side and never meet.
pub const PACE: f32 = 1.0;

/// Air two neighbouring legs keep between their bones, in sums of the mean radii of the
/// two bones: a little more than touching.
pub const CLEAR: f32 = 1.1;

/// Radians a knee is tried swung about the line from its hip to its ankle, in turn, to clear its
/// neighbour: each way up to 1.2, short of the right angle past which it would bend the wrong way.
pub const SWING: [f32; 6] = [0.2, 0.4, 0.6, 0.8, 1.0, 1.2];

/// Halvings that narrow the swing that clears to the least one, so the knee moves smoothly from one
/// frame to the next: four bring it within an eightieth of a radian.
pub const SWING_FINE: u32 = 4;

/// Metres the ground under a walker may fall away per metre it walks in one step before the drop counts
/// as an edge it falls from: the steepest slope a body climbs, `tan(0.95)`, the tilt limit of
/// [`super::stance`]. A small body running down a hill covers several hip heights a frame.
pub const LEDGE: f32 = 1.4;

/// Speed in metres per second under which a rolling body tips onto the face it leans toward.
pub const ROLL_STILL: f32 = 0.05;

/// Hip heights a girdle bobs per unit of the weight on its legs over their mean: it drops as its legs
/// take the weight and rises between their footfalls. A body of middling mass bobs about 0.06 hip
/// heights from top to bottom at a trot, a hundredth at a slow walk.
pub const BOB: f32 = 0.12;

/// Share of [`BOB`] a body bobs from no [`Tune::heft`] to full: a thin body bounces like a gazelle, a
/// fat one lumbers (Duncan, GDC 2015, https://www.youtube.com/watch?v=vcEA41eBOGs; Hecker et al. 2008,
/// "a lumbering gait for large characters").
pub const BOUNCE: [f32; 2] = [1.5, 0.4];

/// Share of a stride the ball of the chest lags that of the hips: the weight passes from the hind legs
/// to the fore, so the two bob as offset balls even at a trot, whose diagonal feet land together.
pub const CHEST_LAG: f32 = 0.08;

/// Share of the bob of the chest the head bobs by, on its own ball: the neck soaks up the rest.
pub const HEAD_SHARE: f32 = 0.3;

/// Share of a stride the ball of the head lags that of the chest.
pub const HEAD_LAG: f32 = 0.06;

/// Radians the back arches and stretches each way at a full gallop, through its neck, its tail and its
/// hips: a flexible spine makes the gallop read (Coros et al. 2011).
pub const FLEX: f32 = 0.2;

/// Share of the pitch of its bob a head turns back against, so it stays steady in space (Coros et al.
/// 2011 tune the pitch of the head to keep its wobble least).
pub const STEADY: f32 = 0.8;
