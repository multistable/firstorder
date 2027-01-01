// SPDX-License-Identifier: Apache-2.0
//! The log line of an arrival whose taking failed, with why that was not kept, and those of the deliveries that a beat took and that bring nothing forward.

use std::str::FromStr as _;

use flow_application::Failure;
use flow_processes::{FailedTaking, NotTaken, Told};
use serde_json::json;
use wire::board::CardId;

use super::{CARD, ORG, written, written_at};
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

/// The deliveries of a beat that bring no reading forward are one log line of their organisation for each of the two reasons, with how many there were: at `debug` where they name no pull, and at `warn`, with the events' names and the paths of the fields at fault, where their bodies could not be read.
///
/// Scenario: the engine's loop tells that it took two deliveries that name no pull, and four whose bodies could not be read, of the event `issues` for no field, and of `push` for its `after` and its `ref`; once under the logger's default, and once where its variable asks for `debug`.
///
/// Expected behavior:
/// - at the default, the second is written alone: one log line at `warn` of the program's own target, `engine.take` that is `unreadable`, with the organisation's id, as `org`, the count 4 and `issues, push (after), push (ref)`, as `deliveries`, and nothing else;
/// - at `debug`, before it, one at `debug`: `engine.take`, whose outcome is `no_pull`, with the organisation's id and the count 2, and nothing else;
/// - neither is anything that the program says to its caller.
#[test]
fn the_deliveries_of_a_beat_that_bring_nothing_forward_are_one_line_for_each_reason() {
    let told = [
        Told::NoPull {
            organisation: ORG.parse().unwrap(),
            count: 2,
        },
        Told::UnreadableDeliveries {
            organisation: ORG.parse().unwrap(),
            count: 4,
            deliveries: [
                ("push", Some("ref")),
                ("push", Some("after")),
                ("issues", None),
            ]
            .map(|(event, field)| (event.parse().unwrap(), field))
            .into(),
        },
    ];

    let default = written(&told);
    let asked = written_at(Some("debug"), &told);

    let no_pull = json!({
        "level": "DEBUG", "target": ENGINE,
        "event": "engine.take", "outcome": "no_pull",
        "org": ORG, "count": 2,
    });
    let unreadable = json!({
        "level": "WARN", "target": ENGINE,
        "event": "engine.take", "outcome": "unreadable",
        "org": ORG, "count": 4, "deliveries": "issues, push (after), push (ref)",
    });
    assert_eq!(default, (vec![None, None], vec![unreadable.clone()]));
    assert_eq!(asked, (vec![None, None], vec![no_pull, unreadable]));
}
