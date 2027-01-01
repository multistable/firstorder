// SPDX-License-Identifier: Apache-2.0
//! The log lines of an effect (an act owed outside) that failed, or whose try was late, and of a call that was left as the engine stopped.

use flow_application::{EffectId, EffectKey, EffectKind, Failure};
use flow_processes::{FailedTry, NotPerformed, Told};
use serde_json::json;

use super::{CARD, ORG, written};
use crate::logged::ENGINE;

/// The engine's log line of an effect that failed names its card and the failure's code, and the code of why that was not kept where it was not; and that of one whose try was late names its card, and no code, since nothing failed that has one.
///
/// Scenario: the engine's loop tells that performing an effect that a card owes failed, the flow's store busy; that it failed so again, and that keeping that failed too, the flow's store lost; and then that a try of it was late.
///
/// Expected behavior:
/// - three log lines at `warn` of the program's own target, each `engine.perform` with the organisation's id, as `org`, and the card's: the first two `failed`, with the code `flow_busy`, the second of them with `flow_lost` as `unkept` too; the third `late`, with nothing else;
/// - none is anything that the program says to its caller.
#[test]
fn an_effects_line_names_the_card_and_whether_its_try_failed_or_was_late() {
    let failed = |unkept| {
        NotPerformed::Failed(FailedTry {
            failure: Failure::Flow(flow_ports::Failure::Busy),
            unkept,
        })
    };
    let lost = Failure::Flow(flow_ports::Failure::Lost);
    let whys = [failed(None), failed(Some(lost)), NotPerformed::Late];

    let (answered, lines) = written(&whys.map(|why| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        effect: EffectKey::ReadPulls(CARD.parse().unwrap()),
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
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "card": CARD, "code": "flow_busy", "unkept": "flow_lost",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "late",
            "org": ORG, "card": CARD,
        }),
    ];
    assert_eq!((answered, lines), (vec![None, None, None], expected));
}

/// The log line of a call that was left as the engine stopped names the effect by its id and its kind, with its organisation, so that a person finds its row, and nothing of what it asked.
///
/// Scenario: the engine's loop tells that the call of an effect that the organisation owes, a reading of a card's pulls, was left.
///
/// Expected behavior:
/// - one log line at `warn` of the program's own target, `engine.perform` with the outcome `left`, the organisation's id, as `org`, the effect's, in the form that the store writes it, and its kind, `read_pulls`, with nothing else;
/// - it is nothing that the program says to its caller.
#[test]
fn a_left_calls_line_names_the_effect_by_its_id_and_its_kind() {
    let (answered, lines) = written(&[Told::Left {
        organisation: ORG.parse().unwrap(),
        effect: EffectId::numbered(0x0194_2f3b_0000_7000_8000_0000_0000_00ef),
        kind: EffectKind::ReadPulls,
    }]);

    let expected = json!({
        "level": "WARN", "target": ENGINE,
        "event": "engine.perform", "outcome": "left",
        "org": ORG, "effect": "01942f3b-0000-7000-8000-0000000000ef", "kind": "read_pulls",
    });
    assert_eq!((answered, lines), (vec![None], vec![expected]));
}
