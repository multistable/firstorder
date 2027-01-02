// SPDX-License-Identifier: Apache-2.0
//! A pause as a member is told it. Held here since it is made of what two stores answered, which this crate's tests can make no store of: what the stores answer is held in the host's tests.

use std::collections::BTreeMap;

use flow_domain::Pause;
use serde_json::json;
use wire::Time;
use wire::board::{ActorId, Seq};
use wire::flow::StandingPause;

use super::told;

/// A pause whose reason holds hidden text says so, and its reason is told as it was written; one whose reason holds none, or that gave none, says nothing of it. Who paused is named as the policy in force names them, and not where it lists nobody of their actor.
///
/// Scenario: the policy in force names the actor 5, `Ada`, and nobody else. Three pauses of hers are told, each with two attempts yet to stop: one whose reason ends in a character that shows nothing, one whose reason shows all that it holds, and one with no reason. And one of the actor 6, with no reason and nothing yet to stop.
///
/// Expected behavior:
/// - the first says that its reason hides text, and tells it with that character;
/// - the second tells its reason and the third none, and neither says that it hides text;
/// - each of the three is by the actor 5, `Ada`, and has two yet to stop;
/// - the last is by the actor 6, with no name.
#[test]
fn a_reason_that_hides_text_says_so() {
    let names = BTreeMap::from([(ActorId::numbered(5), "Ada".to_owned())]);
    let (hiding, plain) = ("The bill is read.\u{e0041}", "The bill is read.");
    let since: Time = serde_json::from_value(json!("2026-12-30T09:00:00Z")).unwrap();
    let of = |by, why: Option<&str>| Pause {
        since,
        by: ActorId::numbered(by),
        why: why.map(str::to_owned),
        line: Seq::new(3).unwrap(),
    };

    let met = [
        told(of(5, Some(hiding)), 2, &names),
        told(of(5, Some(plain)), 2, &names),
        told(of(5, None), 2, &names),
        told(of(6, None), 0, &names),
    ];

    let by_ada = |reason: Option<&str>, reason_hides| StandingPause {
        since,
        by: ActorId::numbered(5),
        name: Some("Ada".to_owned()),
        reason: reason.map(str::to_owned),
        reason_hides,
        stopping: 2,
    };
    let unlisted = StandingPause {
        by: ActorId::numbered(6),
        name: None,
        stopping: 0,
        ..by_ada(None, false)
    };
    assert_eq!(
        met,
        [
            by_ada(Some(hiding), true),
            by_ada(Some(plain), false),
            by_ada(None, false),
            unlisted
        ]
    );
}
