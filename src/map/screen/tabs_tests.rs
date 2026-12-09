//! Tests of the tabs of the map: each level has a picture of its own, and none of them is the
//! picture of Back.

use super::ICONS;
use crate::ui::Icon;

/// Each tab shows a picture the other tabs do not, and never the arrow of Back.
#[test]
fn every_tab_has_its_own_icon() {
    for (at, icon) in ICONS.iter().enumerate() {
        assert_ne!(*icon, Icon::Back);
        assert!(!ICONS[..at].contains(icon));
    }
}
