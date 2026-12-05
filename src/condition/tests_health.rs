//! Tests of the health of the whole robot and of what a hurt part costs, in words.

use super::*;

/// Health is whole on a whole robot, follows the mean of the parts, and reaches 0 exactly when
/// the head or the torso is gone, however whole the rest is.
#[test]
fn health_reaches_zero_when_the_robot_falls() {
    let mut body = Condition::default();
    assert_eq!(body.health(), 1.0);
    body.hurt(Part::LegL, 800.0, true);
    assert!((body.health() - 0.9).abs() < 1e-5);
    let mut head = Condition::default();
    head.hurt(Part::Head, 720.0, true);
    assert!((head.health() - 0.2).abs() < 1e-5);
    head.hurt(Part::Head, 900.0, true);
    assert_eq!(head.health(), 0.0);
    assert!(head.ruined());
}

/// Each hurt part says what it costs: a leg slows, both legs badly hurt crawl, an arm under a
/// quarter holds nothing, and the head and the torso warn that they end the robot.
#[test]
fn a_hurt_part_says_what_it_costs() {
    let mut body = Condition::default();
    body.hurt(Part::LegL, 600.0, true);
    assert_eq!(body.cost(Part::LegL), "slower");
    body.hurt(Part::LegR, 600.0, true);
    assert_eq!(body.cost(Part::LegR), "crawling");
    body.hurt(Part::ArmR, 300.0, true);
    assert_eq!(body.cost(Part::ArmR), "weaker swing");
    body.hurt(Part::ArmR, 180.0, true);
    assert_eq!(body.cost(Part::ArmR), "holds nothing");
    assert_eq!(body.cost(Part::WingL), "less lift");
    assert_eq!(body.cost(Part::BootR), "less thrust");
    assert_eq!(body.cost(Part::Head), "fatal at 0%");
    assert_eq!(body.cost(Part::Torso), "fatal at 0%");
}
