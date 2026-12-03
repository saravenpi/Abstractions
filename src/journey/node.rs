//! One achievement of the tree, as data: what it is called, what it asks for and what must be
//! done before it.

use super::deed::Deed;
use crate::ui::Icon;

/// A branch of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Branch {
    /// Gathering, making and wearing: what keeps the robot going.
    Survive,
    /// The animals of the planets.
    Creatures,
    /// The wingsuit, the ship and the worlds they reach.
    Fly,
    /// Playing with other people.
    Friends,
    /// The pickaxes, rung by rung, and the ores that make them.
    Mine,
}

impl Branch {
    /// Every branch, in the order the screen lists them.
    pub const ALL: [Branch; 5] = [
        Branch::Survive,
        Branch::Mine,
        Branch::Creatures,
        Branch::Fly,
        Branch::Friends,
    ];

    /// Returns the name of the branch.
    pub const fn name(self) -> &'static str {
        match self {
            Branch::Survive => "Survive",
            Branch::Creatures => "Creatures",
            Branch::Fly => "Fly",
            Branch::Friends => "Friends",
            Branch::Mine => "Mine",
        }
    }

    /// Returns the icon of the branch.
    pub const fn icon(self) -> Icon {
        match self {
            Branch::Survive => Icon::Workshop,
            Branch::Creatures => Icon::Animal,
            Branch::Fly => Icon::ShipParked,
            Branch::Friends => Icon::Users,
            Branch::Mine => Icon::Terrain,
        }
    }
}

/// One achievement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    /// What the save file calls it. It never changes.
    pub id: &'static str,
    /// Its name, short enough to stand beside its tile.
    pub name: &'static str,
    /// One plain sentence that says what to do.
    pub sentence: &'static str,
    /// Its picture.
    pub icon: Icon,
    /// The branch it grows on.
    pub branch: Branch,
    /// The ids of the nodes that must be done before it. The first is its parent in the drawing.
    pub needs: &'static [&'static str],
    /// The deed it asks for.
    pub deed: Deed,
    /// The level the deed must reach. Above 1 the node shows its progress.
    pub count: u32,
}

impl Node {
    /// Returns the node of `branch` whose id, name and sentence are `words`, which needs `needs`
    /// and asks for the deed of `goal` at its level.
    pub const fn new(
        branch: Branch,
        words: [&'static str; 3],
        icon: Icon,
        needs: &'static [&'static str],
        goal: (Deed, u32),
    ) -> Self {
        Self {
            id: words[0],
            name: words[1],
            sentence: words[2],
            icon,
            branch,
            needs,
            deed: goal.0,
            count: goal.1,
        }
    }

    /// Returns true when the node is counted: it shows how far along it is.
    pub const fn counted(&self) -> bool {
        self.count > 1
    }
}

/// How one node stands for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Something it needs is not done yet.
    Locked,
    /// Everything it needs is done: it is the next thing to do on its path.
    Open,
    /// It is done.
    Done,
}

impl Standing {
    /// Returns the word the screen shows for the standing.
    pub const fn word(self) -> &'static str {
        match self {
            Standing::Locked => "Locked",
            Standing::Open => "Next",
            Standing::Done => "Done",
        }
    }
}
