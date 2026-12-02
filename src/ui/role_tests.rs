//! The metrics of the roles: the baselines the text engine gives them, every pair of roles on
//! one baseline, what the rounding of a larger screen leaves, and the font file that all of it
//! is counted from.

use super::Role;
use super::font::UNDEFINED_OTF;
use super::font_rig::{be16, table};
use super::role::{ASCENT, CAPITAL, DESCENT, stand};

/// The baselines of the four roles are where the text engine puts them at the 720 reference,
/// and the middle of each line is within a pixel of the middle of its capitals.
#[test]
fn the_roles_have_the_baselines_of_the_text_engine() {
    let under_top: Vec<f32> = Role::ALL.iter().map(|role| role.baseline()).collect();
    assert_eq!(under_top, [68.0, 32.0, 22.0, 18.0]);
    for role in Role::ALL {
        let middle = role.baseline() - role.line() / 2.0;
        let capitals = CAPITAL * role.size() / 2.0;
        assert!(
            middle >= capitals,
            "{role:?}: a line is centred on its capitals"
        );
        assert!(role.line() % 4.0 == 0.0 && role.baseline().fract() == 0.0);
        let small = role == Role::Title || middle - capitals <= 1.01;
        assert!(
            small,
            "{role:?}: {middle} over the baseline, capitals {capitals}"
        );
    }
}

/// For every pair of roles, a text of one seated in a line of the other takes the box of the
/// line and has its baseline where the baseline of the line is: exactly at the 720 reference.
#[test]
fn every_pair_of_roles_shares_one_baseline() {
    for main in Role::ALL {
        for role in Role::ALL {
            let (above, under) = stand(role, main);
            assert_eq!(
                above + role.baseline(),
                main.baseline(),
                "{role:?} in {main:?}"
            );
            assert_eq!(
                above + role.line() + under,
                main.line(),
                "{role:?} in {main:?}"
            );
            assert!(above % 2.0 == 0.0 && under % 2.0 == 0.0, "{above} {under}");
            assert_eq!(above >= 0.0, role.size() <= main.size());
        }
    }
}

/// On a larger screen the text engine rounds each baseline to a pixel of the screen, so two
/// roles may stand apart by what it rounds: 2 pixels of the screen at most, and 1 at most
/// for small beside body text, at every scale from 720 to 2160 pixels of height.
#[test]
fn the_baselines_stay_within_the_rounding_of_the_screen() {
    for scale in [1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
        for main in Role::ALL {
            for role in Role::ALL {
                let (above, _) = stand(role, main);
                let apart = (role.baseline_at(scale) + above - main.baseline_at(scale)).abs();
                assert!(
                    apart * scale <= 2.01,
                    "{role:?} in {main:?} at {scale}: {apart}"
                );
            }
        }
        let (above, _) = stand(Role::Small, Role::Body);
        let apart = Role::Small.baseline_at(scale) + above - Role::Body.baseline_at(scale);
        assert!(
            apart.abs() * scale <= 1.01,
            "small in body at {scale}: {apart}"
        );
    }
}

/// The font file has the rise, the fall and the capital height every baseline is counted
/// from.
#[test]
fn the_font_keeps_the_metrics_of_one_baseline() {
    let data = UNDEFINED_OTF;
    let units = be16(data, table(data, b"head") + 18) as f32;
    let metrics = table(data, b"hhea");
    let ascent = f32::from(be16(data, metrics + 4) as u16 as i16) / units;
    let descent = -f32::from(be16(data, metrics + 6) as u16 as i16) / units;
    let capital = f32::from(be16(data, table(data, b"OS/2") + 88) as u16 as i16) / units;
    assert!((ascent - ASCENT).abs() < 1e-3, "{ascent}");
    assert!((descent - DESCENT).abs() < 1e-3, "{descent}");
    assert!((capital - CAPITAL).abs() < 1e-3, "{capital}");
}
