// SPDX-License-Identifier: Apache-2.0
//! The log lines of an effect (an act owed outside) that failed, or whose try was late, and of a call that was left as the engine stopped.

use flow_application::{EffectKey, Failure};
use flow_processes::{FailedTry, NotPerformed, Told};
use serde_json::json;

use super::{CARD, EFFECT, ORG, effect, written};
use crate::logged::ENGINE;

/// The id of a consent that owes the binding of its installation.
const CONSENT: &str = "0199c0de-0000-7000-8000-00000000000c";

/// The engine's log line of an effect that failed names its card, its id, its kind and the failure's code, and the code of why that was not kept where it was not; and that of one whose try was late names the same of it, and no code, since nothing failed that has one.
///
/// Scenario: the engine's loop tells that performing an effect that a card owes failed, the flow's store busy; that it failed so again, and that keeping that failed too, the flow's store lost; and then that a try of it was late.
///
/// Expected behavior:
/// - three log lines at `warn` of the program's own target, each `engine.perform` with the organisation's id, as `org`, the card's, the effect's and its kind, `read_pulls`: the first two `failed`, with the code `flow_busy`, the second of them with `flow_lost` as `unkept` too; the third `late`, with nothing else;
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
        effect: effect(),
        key: EffectKey::ReadPulls(CARD.parse().unwrap()),
        why,
    }));

    let expected = vec![
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "card": CARD, "effect": EFFECT, "kind": "read_pulls",
            "code": "flow_busy",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "card": CARD, "effect": EFFECT, "kind": "read_pulls",
            "code": "flow_busy", "unkept": "flow_lost",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "late",
            "org": ORG, "card": CARD, "effect": EFFECT, "kind": "read_pulls",
        }),
    ];
    assert_eq!((answered, lines), (vec![None, None, None], expected));
}

/// The engine's log line of an effect that a consent owes names the consent in the card's place, beside the effect's id and its kind, and has no card.
///
/// Scenario: the engine's loop tells that performing the binding of an installation, which a consent owes, failed, access's store busy; and then that a try of it was late.
///
/// Expected behavior:
/// - two log lines at `warn` of the program's own target, each `engine.perform` with the organisation's id, as `org`, the consent's, as `consent`, the effect's and its kind, `bind_installation`, and no `card`: the first `failed`, with the code `access_busy`; the second `late`, with nothing else.
#[test]
fn the_line_of_an_effect_that_a_consent_owes_names_the_consent() {
    let failed = NotPerformed::Failed(FailedTry {
        failure: Failure::Access(access_application::Failure::Busy),
        unkept: None,
    });

    let (answered, lines) = written(&[failed, NotPerformed::Late].map(|why| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        effect: effect(),
        key: EffectKey::BindInstallation(CONSENT.parse().unwrap()),
        why,
    }));

    let expected = vec![
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "failed",
            "org": ORG, "consent": CONSENT, "effect": EFFECT, "kind": "bind_installation",
            "code": "access_busy",
        }),
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "late",
            "org": ORG, "consent": CONSENT, "effect": EFFECT, "kind": "bind_installation",
        }),
    ];
    assert_eq!((answered, lines), (vec![None, None], expected));
}

/// The log line of a call that was left as the engine stopped names the effect by its id and its kind, with its organisation and who owes it, as the line of one that failed does, so that a person finds its row and joins the two, and nothing of what it asked.
///
/// Scenario: the engine's loop tells that the calls of two effects that the organisation owes, a reading of a card's pulls and a binding of an installation, were left.
///
/// Expected behavior:
/// - each is one log line at `warn` of the program's own target, `engine.perform` with the outcome `left`, the organisation's id, as `org`, the card's or the consent's, the effect's, in the form that the store writes it, and its kind, `read_pulls` and `bind_installation`, with nothing else;
/// - neither is anything that the program says to its caller.
#[test]
fn a_left_calls_line_names_the_effect_by_its_id_and_its_kind() {
    let keys = [
        EffectKey::ReadPulls(CARD.parse().unwrap()),
        EffectKey::BindInstallation(CONSENT.parse().unwrap()),
    ];

    let (answered, lines) = written(&keys.map(|key| Told::Left {
        organisation: ORG.parse().unwrap(),
        effect: effect(),
        key,
    }));

    let owed = [
        ("card", CARD, "read_pulls"),
        ("consent", CONSENT, "bind_installation"),
    ];
    let expected = owed.map(|(owes, id, kind)| {
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.perform", "outcome": "left",
            "org": ORG, owes: id, "effect": EFFECT, "kind": kind,
        })
    });
    assert_eq!((answered, lines), (vec![None, None], expected.to_vec()));
}
