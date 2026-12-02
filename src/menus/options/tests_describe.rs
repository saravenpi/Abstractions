//! Tests of the descriptions and of the accessibility tab: every setting says what it does, and
//! the tab sits before the reference.

use super::Tab;
use super::describe::{describe, describe_general, described};
use super::field::{Bind, Field};
use super::tests_width::FIELDS;

/// Every setting but a key has one sentence, short enough for the line under the rows, from one
/// of the two tables and not from both.
#[test]
fn every_setting_is_described() {
    for field in FIELDS {
        let said = described(field);
        assert!(!said.is_empty(), "{field:?} has no description");
        assert!(said.len() <= 80, "{field:?}: {} characters", said.len());
        assert!(said.ends_with('.'), "{field:?}: {said}");
        let twice = !describe(field).is_empty() && !describe_general(field).is_empty();
        assert!(!twice, "{field:?} is described twice");
    }
    assert_eq!(described(Field::Key(Bind::Jump)), "");
}

/// The accessibility tab is one of the tabs, after the general one and before the reference,
/// and it has a name and an icon.
#[test]
fn the_accessibility_tab_is_listed() {
    let at = |tab: Tab| Tab::ALL.iter().position(|listed| *listed == tab);
    assert_eq!(at(Tab::General).map(|at| at + 1), at(Tab::Access));
    assert_eq!(at(Tab::Access).map(|at| at + 1), at(Tab::Help));
    assert_eq!(Tab::ALL.last(), Some(&Tab::Help));
    let (icon, name) = Tab::Access.face();
    assert!(icon.is_some() && !name.is_empty());
}
