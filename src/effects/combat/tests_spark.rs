//! Tests of the sparks of a blow: they leave the canvas plan and fly out of the struck surface as
//! glowing streaks of the soft sheet.

use bevy::prelude::*;

use super::look::{Form, Spec};
use super::spark::shed;
use crate::effects::{Look, Puff};

/// The burst of eight sparks of a blow becomes eight spark streaks thrown out of the surface, in the
/// colour of the blow under 1, and the rest of the plan stays for the canvas.
#[test]
fn sparks_leave_the_canvas_as_streaks() {
    let spec = |form| Spec {
        form,
        colour: Vec3::new(2.0, 1.6, 0.6),
        size: 0.6,
        life: 0.3,
    };
    let plan = [
        Some(spec(Form::Star(8))),
        Some(spec(Form::Streaks(8))),
        None,
        None,
    ];
    let mut thrown: Vec<Puff> = Vec::new();
    let place = (Vec3::Y, Vec3::X, Vec3::Y);
    let kept = shed(plan, place, 7, &mut |p| thrown.push(p));
    assert_eq!(kept, [Some(spec(Form::Star(8))), None, None, None]);
    assert_eq!(thrown.len(), 8);
    for spark in &thrown {
        assert_eq!(spark.look, Look::Spark);
        assert!(spark.velocity.dot(Vec3::X) > 0.0, "{}", spark.velocity);
        assert!(spark.colour.iter().all(|c| *c <= 1.0));
        assert!(spark.ground.0.y < 1.0);
    }
}
