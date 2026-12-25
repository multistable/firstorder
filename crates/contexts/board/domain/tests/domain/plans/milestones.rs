// SPDX-License-Identifier: Apache-2.0
//! A milestone's life, derived from its check and from the pieces that it follows: pending, due, passed, rejected or not needed.

use std::collections::BTreeMap;

use firstorder_board_domain::{MilestoneState, milestone_state, passed};
use serde_json::json;
use wire::Open;
use wire::board::plan::{Id, Milestone};
use wire::board::{CheckState, Role};

use super::{LEAST, checks, cut_as, plan};

/// The pieces and the milestone of the tests: the pieces `read` and `write`, and the milestone `pilot`, which follows both.
const PIECES: &str = r#"
[[piece]]
id = "read"
title = "Read"
done_when = "Read."

[[piece]]
id = "write"
title = "Write"
done_when = "Written."

[[milestone]]
id = "pilot"
title = "Pilot"
after = ["read", "write"]
"#;

/// Returns the milestone `pilot`.
fn pilot() -> Milestone {
    plan(&format!("{LEAST}{PIECES}")).milestone.remove(0)
}

/// Returns the check of `pilot` in `state`.
fn check(state: Open<CheckState>) -> BTreeMap<Id, Open<CheckState>> {
    [("pilot".parse().unwrap(), state)].into()
}

/// A milestone is pending until every piece that it follows has landed, and due once they have, while its check is pending, absent or in a state that the program does not know; it has passed where its check passed or was waived, is rejected where it was rejected or failed, and is not needed where it was set so.
///
/// Scenario: `pilot`, beside `read` and `write` cut with their cards working, beside both in done, and beside `read` in done and `write` in dropped, with its check absent, pending, and in a state that the program does not know; then with its check in each of the program's other states, beside both working.
///
/// Expected behavior:
/// - with its check absent, pending or unknown, it is pending while either card works or one closed in dropped, and due once both are in done;
/// - passed and waived are passed, and `passed` holds of them alone;
/// - rejected and failed are rejected;
/// - not needed is not needed.
#[test]
fn a_milestones_state_is_its_checks_and_its_pieces() {
    let text = format!("{LEAST}{PIECES}");
    let working = cut_as(&text, Role::Working);
    let landed = cut_as(&text, Role::Done);
    let mut half = landed.clone();
    half.get_mut(&"write".parse::<Id>().unwrap()).unwrap().role = Open::Known(Role::Dropped);
    let waiting = [
        BTreeMap::new(),
        check(Open::Known(CheckState::Pending)),
        check(Open::Unknown(json!("paused"))),
    ];

    for milestones in &waiting {
        assert_eq!(
            milestone_state(&pilot(), &working, milestones),
            MilestoneState::Pending
        );
        assert_eq!(
            milestone_state(&pilot(), &half, milestones),
            MilestoneState::Pending
        );
        assert_eq!(
            milestone_state(&pilot(), &landed, milestones),
            MilestoneState::Due
        );
        assert!(!passed(&pilot().id, milestones));
    }
    for (state, expected, has_passed) in [
        (CheckState::Passed, MilestoneState::Passed, true),
        (CheckState::Waived, MilestoneState::Passed, true),
        (CheckState::Rejected, MilestoneState::Rejected, false),
        (CheckState::Failed, MilestoneState::Rejected, false),
        (CheckState::NotNeeded, MilestoneState::NotNeeded, false),
    ] {
        let milestones = checks(&[("pilot", state)]);
        assert_eq!(
            milestone_state(&pilot(), &working, &milestones),
            expected,
            "{state:?}"
        );
        assert_eq!(passed(&pilot().id, &milestones), has_passed, "{state:?}");
    }
}
