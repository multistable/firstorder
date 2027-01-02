// SPDX-License-Identifier: Apache-2.0
//! The log lines of an effect (an act owed outside) that failed, or whose try was late, of a reading that the forge itself failed, and of a call that was left as the engine stopped.

use flow_application::{EffectId, EffectKey, Failure};
use flow_processes::{FailedTry, NotPerformed, Told};
use landing_application::Failed;
use serde_json::json;

use super::{CARD, ORG, written};
use crate::logged::{ENGINE, engine};

/// The id of a consent that owes the binding of its installation.
const CONSENT: &str = "0199c0de-0000-7000-8000-00000000000c";

/// The effect of the engine's log lines in these tests, by its id as a line writes it: that of [`effect`].
const EFFECT: &str = "01942f3b-0000-7000-8000-0000000000ef";

/// Returns the id of the effect of the engine's log lines in these tests, as the engine holds it.
const fn effect() -> EffectId {
    EffectId::numbered(0x0194_2f3b_0000_7000_8000_0000_0000_00ef)
}

/// The log line of a reading that the forge itself failed follows a failed beat's: it names the organisation, the card and the effect each by its id, the effect by its kind too and the failure by its code, and nothing that the forge said, nor the time that it named.
///
/// Scenario: the engine's loop tells that the forge failed the reading of a card's pulls, refused, limited until a time, unreachable and unreadable.
///
/// Expected behavior:
/// - a log line each at `warn`, `engine.read` that `failed`, of the organisation's id, the card's, the effect's with its kind, `read_pulls`, and the code `forge_refused`, `forge_limited`, `forge_unreachable` or `forge_unreadable`, and nothing else.
#[test]
fn a_failed_readings_line_names_the_card_the_effect_and_the_code_alone() {
    let card = CARD.parse().unwrap();
    let until = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    let failed = [
        Failed::Refused,
        Failed::Limited { until },
        Failed::Unreachable,
        Failed::Unreadable,
    ];

    let (answered, lines) = written(&failed.map(|failed| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        effect: effect(),
        key: EffectKey::ReadPulls(card),
        why: NotPerformed::NotRead(failed),
    }));

    let said = |code: &str| {
        let mut line = engine("engine.read", Some(ORG), Some(card), code);
        line["effect"] = json!(EFFECT);
        line["kind"] = json!("read_pulls");
        line
    };
    assert_eq!(answered, [None, None, None, None]);
    assert_eq!(
        lines,
        [
            said("forge_refused"),
            said("forge_limited"),
            said("forge_unreachable"),
            said("forge_unreadable"),
        ]
    );
}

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
