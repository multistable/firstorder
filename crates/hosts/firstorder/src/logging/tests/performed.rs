// SPDX-License-Identifier: Apache-2.0
//! The log lines of an effect (an act owed outside) whose try failed, or was late.

use flow_application::Failure;
use flow_processes::{NotPerformed, Told};
use serde_json::json;

use super::{CARD, ORG, written};
use crate::logged::ENGINE;

/// The engine's log line of an effect whose try failed names its card and the failure's code; and that of one whose try was late names its card, and no code, since nothing failed that has one.
///
/// Scenario: the engine's loop tells that the try of an effect that a card owes failed, the flow's store busy; and then that another try of it was late.
///
/// Expected behavior:
/// - two log lines at `warn` of the program's own target, each `engine.perform` with the organisation's id, as `org`, and the card's: the first `failed`, with the code `flow_busy`; the second `late`, with nothing else;
/// - neither is anything that the program says to its caller.
#[test]
fn an_effects_line_names_the_card_and_whether_its_try_failed_or_was_late() {
    let whys = [
        NotPerformed::Failed(Failure::Flow(flow_ports::Failure::Busy)),
        NotPerformed::Late,
    ];

    let (answered, lines) = written(&whys.map(|why| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        card: CARD.parse().unwrap(),
        why,
    }));

    let expected = vec![
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "card": CARD, "code": "flow_busy",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "late",
            "org": ORG, "card": CARD,
        }),
    ];
    assert_eq!((answered, lines), (vec![None, None], expected));
}
