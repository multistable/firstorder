// SPDX-License-Identifier: Apache-2.0
//! The log lines of an effect (an act owed outside) that failed, or whose try was late.

use flow_application::{EffectKey, Failure};
use flow_processes::{FailedTry, NotPerformed, Told};
use serde_json::json;

use super::{CARD, ORG, written};
use crate::logged::ENGINE;

/// The id of a consent that owes the binding of its installation.
const CONSENT: &str = "0199c0de-0000-7000-8000-00000000000c";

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

/// The engine's log line of an effect that a consent owes names the consent in the card's place, and has no card.
///
/// Scenario: the engine's loop tells that performing the binding of an installation, which a consent owes, failed, access's store busy; and then that a try of it was late.
///
/// Expected behavior:
/// - two log lines at `warn` of the program's own target, each `engine.perform` with the organisation's id, as `org`, and the consent's, as `consent`, and no `card`: the first `failed`, with the code `access_busy`; the second `late`, with nothing else.
#[test]
fn the_line_of_an_effect_that_a_consent_owes_names_the_consent() {
    let failed = NotPerformed::Failed(FailedTry {
        failure: Failure::Access(access_application::Failure::Busy),
        unkept: None,
    });

    let (answered, lines) = written(&[failed, NotPerformed::Late].map(|why| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        effect: EffectKey::BindInstallation(CONSENT.parse().unwrap()),
        why,
    }));

    let expected = vec![
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "consent": CONSENT, "code": "access_busy",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "late",
            "org": ORG, "consent": CONSENT,
        }),
    ];
    assert_eq!((answered, lines), (vec![None, None], expected));
}
