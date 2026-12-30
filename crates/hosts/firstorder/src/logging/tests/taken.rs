// SPDX-License-Identifier: Apache-2.0
//! The log line of an arrival whose taking failed, with why that was not kept.

use std::str::FromStr as _;

use flow_application::Failure;
use flow_processes::{FailedTaking, NotTaken, Told};
use serde_json::json;
use wire::board::CardId;

use super::{CARD, ORG, written};
use crate::logged::ENGINE;

/// Returns that an arrival was not taken since its taking failed for `failure`, and that keeping that failed for `unkept`, or did not fail.
pub(super) fn failed(failure: Failure, unkept: Option<Failure>) -> NotTaken {
    NotTaken::Failed(FailedTaking { failure, unkept })
}

/// The engine's log line of a failed taking that was not kept is one, and says both by their codes: what failed, and why that was not kept.
///
/// Scenario: the engine's loop tells that the taking of an organisation's next arrival found that the arrival's card is not held, and that this was not kept, since the flow's store was busy.
///
/// Expected behavior:
/// - one log line at `warn` of the program's own target: `engine.take` that `failed`, with the organisation's id, as `org`, the code `no_such_card`, and `unkept`, `flow_busy`, and nothing else;
/// - it is nothing that the program says to its caller.
#[test]
fn a_failed_taking_that_was_not_kept_is_one_line_with_both_codes() {
    let missing = Failure::NoSuchCard(CardId::from_str(CARD).unwrap());
    let busy = Failure::Flow(flow_ports::Failure::Busy);
    let told = [Told::NotTaken {
        organisation: ORG.parse().unwrap(),
        why: failed(missing, Some(busy)),
    }];

    let (answered, lines) = written(&told);

    let line = json!({
        "level": "WARN", "target": ENGINE,
        "event": "engine.take", "outcome": "failed",
        "org": ORG, "code": "no_such_card", "unkept": "flow_busy",
    });
    assert_eq!((answered, lines), (vec![None], vec![line]));
}
