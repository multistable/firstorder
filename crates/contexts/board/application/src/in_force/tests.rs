// SPDX-License-Identifier: Apache-2.0
//! A declared tag as the policy in force gives it: its hold, as the policy writes it. Held here since a caller reads the policy in force through `judging`, which needs access's store beside the board's, and this crate's tests can make no store of access's.

use std::collections::BTreeMap;

use wire::policy::{Hold, Stops, Tag};

use super::one;

/// Returns a declared tag of the policy that means `means`, whose hold is `hold`, and that gives no other effect.
fn tag(means: &str, hold: Option<Hold>) -> Tag {
    Tag {
        means: means.to_owned(),
        group: None,
        set_by: Vec::new(),
        route: None,
        card_type: None,
        accept: None,
        hold,
        runner: None,
        scope: None,
        require: Vec::new(),
    }
}

/// A declared tag carries its hold as the policy writes it, and a tag that stops nothing carries none.
///
/// Scenario: the policy declares four tags, no person of it having an actor: one that stops turns, one that stops writes, one that stops landing, and one that stops nothing.
///
/// Expected behavior:
/// - the first holds turns, the second writes and the third landing;
/// - the fourth holds nothing.
#[test]
fn a_declared_tag_carries_its_hold_as_the_policy_writes_it() {
    let hold = |what| Some(Hold { what });
    let written = [
        tag("Paused.", hold(Stops::Turns)),
        tag("Frozen.", hold(Stops::Writes)),
        tag("Parked.", hold(Stops::Landing)),
        tag("Plain.", None),
    ];

    let carried = written.map(|written| one(&written, &BTreeMap::new()).hold);

    assert_eq!(
        carried,
        [
            hold(Stops::Turns),
            hold(Stops::Writes),
            hold(Stops::Landing),
            None
        ]
    );
}
