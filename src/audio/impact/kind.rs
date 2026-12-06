//! What an impact sound is of, and what was struck: the two names a [`super::Strike`] carries.

use crate::audio::Outer;

/// Which impact sound plays. Each one is a recipe of a few layers in [`super::layers`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// An edge drawn through: a hiss of the edge over the contact.
    Slash,
    /// A point driven in: a narrow tick.
    Pierce,
    /// A blunt blow: a deep thud over the contact.
    Blunt,
    /// A bullet that lands: a sharp crack and a short whip.
    Bullet,
    /// A blast: a boom, a crack and debris.
    Blast,
    /// Jaws that close: two crunches.
    Bite,
    /// Claws that rake: three scrapes in a row.
    Claw,
    /// A glob of spit that lands: a wet slap.
    Splat,
    /// A big limb or body thrown at a foe: a low push of air.
    Lunge,
    /// A dodge: a quick swish and a scuff of the feet.
    Dodge,
    /// A parry: a bright clang and a ringing edge.
    Parry,
    /// A blow taken on a guard: a dull clank.
    Guard,
    /// A guard or a poise broken: a crack and a jolt.
    Stagger,
    /// A killing blow: a low thud and the body giving way.
    Kill,
    /// The far report of a gunshot: the roll of it and the slap of what it bounces off.
    Report,
    /// A spent casing on the ground: three small bounces.
    Casing,
    /// The bolt of a rifle worked: two clacks.
    Bolt,
    /// A ramrod down a barrel: a scrape and two taps.
    Ramrod,
    /// A round seated: a click.
    Load,
    /// A pick on stone, ore or crystal that does not break it: the tick of the point, three modes
    /// of what was struck, grit, and a low knock as heavy as the matter is dense.
    Chip,
    /// A blow refused: a tool too soft for the stone, ground no dig opens or a fill the pack cannot
    /// pay. The point ticks, the stone rings short, the tool rings back and bounces once.
    Clank,
    /// A pick in soil: a crunch of grains, a dull thud and a trickle, and no ring.
    Dig,
    /// An axe in wood: a hollow thock and splinters.
    Chop,
    /// The foot of a big animal: a low thump felt more than heard, and the ground that rumbles.
    Footfall,
    /// The ground struck by a stomp: a boom and a rolling tail, the shock wave that runs out.
    Quake,
    /// A big animal at a run: thumps over a long rumble.
    Stampede,
    /// A spit thrown from a mouth: a wet hork.
    Spew,
    /// A bow loosed: the string slaps home, the limbs snap and the arrow hisses away.
    Twang,
    /// An arrow drawn from the quiver and nocked: a rustle of fletching and a tap of wood.
    Nock,
    /// A charge beam fired: a crack, a falling zap and the hum of the emitter.
    Zap,
    /// A cell seated in a charge beam: a latch, then the whine of the emitter charging.
    Cell,
    /// A launcher fired: a deep hollow thoomp and the hiss of the shell leaving the tube.
    Tube,
    /// A shell slid down a launcher: a scrape, a thunk as it seats and the latch.
    Slide,
    /// A magazine swapped in a carbine: the release, the empty out, the full one slapped in and
    /// the handle racked.
    Magazine,
    /// A shotgun broken open: the clack of the action and the two spent hulls that pop out.
    Breech,
    /// The robot of this machine hurt: a short clank of its plate and the stutter of a servo.
    Hurt,
    /// The robot of this machine hurt hard: a muffled, heavy clank and a longer stutter.
    Wrecked,
    /// Bare hands in the ground: a pat of the palm, a crumble and a trickle, and no tool.
    Scoop,
    /// A crack that grows: ticks of the fracture and a short groan of the stone, or a crumble of
    /// soil. It rises in pitch and level with the stage of the crack.
    Creak,
    /// The blow that breaks: the snap of the fracture, a low thump, the lower modes of the piece
    /// that comes free and a burst of grit.
    Split,
    /// The debris of a break settling: ticks of chips that fall over about 0.6 s, and a trickle.
    Debris,
    /// A piece taken into the pack: a small tick and a soft knock.
    Pickup,
}

impl Kind {
    /// Every kind, in code order.
    pub const ALL: [Kind; 42] = [
        Kind::Slash,
        Kind::Pierce,
        Kind::Blunt,
        Kind::Bullet,
        Kind::Blast,
        Kind::Bite,
        Kind::Claw,
        Kind::Splat,
        Kind::Lunge,
        Kind::Dodge,
        Kind::Parry,
        Kind::Guard,
        Kind::Stagger,
        Kind::Kill,
        Kind::Report,
        Kind::Casing,
        Kind::Bolt,
        Kind::Ramrod,
        Kind::Load,
        Kind::Chip,
        Kind::Clank,
        Kind::Dig,
        Kind::Chop,
        Kind::Footfall,
        Kind::Quake,
        Kind::Stampede,
        Kind::Spew,
        Kind::Twang,
        Kind::Nock,
        Kind::Zap,
        Kind::Cell,
        Kind::Tube,
        Kind::Slide,
        Kind::Magazine,
        Kind::Breech,
        Kind::Hurt,
        Kind::Wrecked,
        Kind::Scoop,
        Kind::Creak,
        Kind::Split,
        Kind::Debris,
        Kind::Pickup,
    ];
}

/// What was struck, as far as its sound goes: how high it rings and how fast it dies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Matter {
    /// Bare flesh or a soft body: a wet, dead thud.
    Flesh,
    /// Hide: a dull slap.
    Hide,
    /// The cuticle of a segmented body: a dry crack.
    Shell,
    /// A plate or a scute: a hard knock.
    Plate,
    /// Bone: a short knock.
    Bone,
    /// Horn, antler or a tusk: a clear knock.
    Horn,
    /// The metal plate of the robot: a ring.
    Robot,
    /// Stone: a bright, short ring.
    Stone,
    /// Wood: a hollow, short knock.
    Wood,
    /// Soil: a thud with no ring.
    Soil,
    /// A clear crystal or a glass: a high, long ring.
    Crystal,
    /// A soft, dense ore such as copper or galena: a low clink that dies fast.
    SoftOre,
    /// A hard, dense ore such as ironstone or chromite: a heavy, short clink.
    HardOre,
}

impl Matter {
    /// Every matter, in code order.
    pub const ALL: [Matter; 13] = [
        Matter::Flesh,
        Matter::Hide,
        Matter::Shell,
        Matter::Plate,
        Matter::Bone,
        Matter::Horn,
        Matter::Robot,
        Matter::Stone,
        Matter::Wood,
        Matter::Soil,
        Matter::Crystal,
        Matter::SoftOre,
        Matter::HardOre,
    ];

    /// Returns the matter of the outer layer `outer` of a struck body.
    pub fn of(outer: Outer) -> Self {
        match outer {
            Outer::Flesh => Matter::Flesh,
            Outer::Hide => Matter::Hide,
            Outer::Shell => Matter::Shell,
            Outer::Plate => Matter::Plate,
            Outer::Bone => Matter::Bone,
            Outer::Horn => Matter::Horn,
            Outer::RobotPlate => Matter::Robot,
            Outer::Ground | Outer::Soil => Matter::Soil,
            Outer::Stone => Matter::Stone,
            Outer::Crystal => Matter::Crystal,
        }
    }

    /// Returns true for matter that rings when struck, and false for matter that only thuds.
    pub fn rings(self) -> bool {
        !matches!(self, Matter::Flesh | Matter::Hide | Matter::Soil)
    }
}
