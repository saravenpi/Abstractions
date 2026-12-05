//! Deeds: the things the game can see the player do. A tracker raises the level of a deed when
//! a real message or a change of a resource proves it; an achievement asks for a deed at a
//! level. The key of a deed is what the save file keeps, so it never changes.

/// One thing the player can be seen doing. Its level is how far it went: 1 for a deed done
/// once, a count for a deed that is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Deed {
    /// Played in the world, past the boot screen.
    Woke,
    /// Opened the journey screen.
    Journal,
    /// Held a tool.
    Held,
    /// Kinds of stone carried at once.
    Stone,
    /// Carried a log.
    Log,
    /// Carried a plank.
    Plank,
    /// Put a workbench on the ground.
    Bench,
    /// Put a torch on the ground.
    Torch,
    /// Put a chest on the ground.
    Chest,
    /// Tools carried that the player made, the starter kit left out.
    Tool,
    /// Pieces of armor worn at once.
    Armor,
    /// Wore a backpack.
    Bag,
    /// Carried a firearm.
    Gun,
    /// Stood at the workshop of the home base.
    Workshop,
    /// Animal species of one planet seen.
    Animals,
    /// Opened the field guide.
    Guide,
    /// Parts cut off dead animals.
    Cuts,
    /// Threw a tool.
    Thrown,
    /// A boss died.
    Boss,
    /// Saw an animal on a world that is not home.
    Alien,
    /// Spread the wingsuit.
    Wings,
    /// Took the seat of the ship.
    Boarded,
    /// Lifted the ship off the ground.
    Liftoff,
    /// Landed the ship slowly enough not to hurt it.
    SoftLanding,
    /// Flew the ship above the air.
    Space,
    /// Flew a closed path that clears the ground.
    Orbit,
    /// Landed on the home planet after a flight in space.
    Returned,
    /// Walked on a moon.
    Moon,
    /// Walked on a planet that is not home.
    Planet,
    /// Worlds walked on, home included.
    Worlds,
    /// Went into warp.
    Warp,
    /// Flew in another star system.
    Star,
    /// Opened the map.
    Map,
    /// Dropped a pin.
    Pin,
    /// Let the autopilot fly a course.
    Course,
    /// Played in a world other players can join.
    Shared,
    /// Players in the world at once, this one included.
    Company,
    /// The best mining tier of a pickaxe carried, from 1 for basalt or flint to 5.
    Pick,
    /// The hardest ore carried, as the tier of the pick its head would make.
    Ore,
    /// Walked on a desert world.
    Desert,
    /// Walked on an ice world.
    Ice,
    /// Walked on a barren world.
    Barren,
    /// Walked on a lava world.
    Lava,
    /// Walked on an ocean or island world that is not home.
    Shore,
    /// Flew the ship in the air of a gas giant.
    Giant,
    /// Flew in another galaxy.
    Galaxy,
}

impl Deed {
    /// Every deed with its key, in declaration order.
    pub const ALL: [(Deed, &'static str); 46] = [
        (Deed::Woke, "woke"),
        (Deed::Journal, "journal"),
        (Deed::Held, "held"),
        (Deed::Stone, "stone"),
        (Deed::Log, "log"),
        (Deed::Plank, "plank"),
        (Deed::Bench, "bench"),
        (Deed::Torch, "torch"),
        (Deed::Chest, "chest"),
        (Deed::Tool, "tool"),
        (Deed::Armor, "armor"),
        (Deed::Bag, "bag"),
        (Deed::Gun, "gun"),
        (Deed::Workshop, "workshop"),
        (Deed::Animals, "animals"),
        (Deed::Guide, "guide"),
        (Deed::Cuts, "cuts"),
        (Deed::Thrown, "thrown"),
        (Deed::Boss, "boss"),
        (Deed::Alien, "alien"),
        (Deed::Wings, "wings"),
        (Deed::Boarded, "boarded"),
        (Deed::Liftoff, "liftoff"),
        (Deed::SoftLanding, "soft_landing"),
        (Deed::Space, "space"),
        (Deed::Orbit, "orbit"),
        (Deed::Returned, "returned"),
        (Deed::Moon, "moon"),
        (Deed::Planet, "planet"),
        (Deed::Worlds, "worlds"),
        (Deed::Warp, "warp"),
        (Deed::Star, "star"),
        (Deed::Map, "map"),
        (Deed::Pin, "pin"),
        (Deed::Course, "course"),
        (Deed::Shared, "shared"),
        (Deed::Company, "company"),
        (Deed::Pick, "pick"),
        (Deed::Ore, "ore"),
        (Deed::Desert, "desert"),
        (Deed::Ice, "ice"),
        (Deed::Barren, "barren"),
        (Deed::Lava, "lava"),
        (Deed::Shore, "shore"),
        (Deed::Giant, "giant"),
        (Deed::Galaxy, "galaxy"),
    ];

    /// Returns the key of the deed in a save file. It never changes.
    pub const fn key(self) -> &'static str {
        Self::ALL[self as usize].1
    }
}
