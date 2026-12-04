//! The icon of each of the four intents: what a tool with no parts to draw shows in place of its
//! picture.

use crate::craft::build::Intent;
use crate::ui::Icon;

/// Returns the icon of `intent`.
pub fn icon(intent: Intent) -> Icon {
    match intent {
        Intent::Cut => Icon::Cut,
        Intent::Pierce => Icon::Pierce,
        Intent::Crush => Icon::Crush,
        Intent::Throw => Icon::Throw,
    }
}
