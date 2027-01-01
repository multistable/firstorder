// SPDX-License-Identifier: Apache-2.0
//! Law 13 of an old log: a line that cites a person's words, which an older program wrote for a turn and no command writes any longer, folds as it did.

use firstorder_board_domain::{Attempt, Card, Decision};
use serde_json::json;
use wire::access::{Kind, Role as PersonRole};
use wire::board::{
    Addressee, Ask, AskKind, AskOption, Check, CheckState, Command, Comment, CommentId, Need, Role,
    Subject,
};
use wire::log::Event;
use wire::{Open, Time};

use super::{fold, later};
use crate::fixtures::{apply, bug, engineer, id, now, person, reporter, turn};

/// Returns the reporter's bug in intake, awaiting a decision, with the reporter's comment 32 and ada's comment 33, an open ask of an acceptance, 71, and the check `lint`, failed.
fn spoken_of() -> Card {
    let said = |n| {
        Command::Comment(Comment {
            comment: id(n),
            body: "As you say.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        })
    };
    let asked = Command::Ask(Ask {
        ask: id(71),
        kind: AskKind::Acceptance,
        to: Addressee::Engineer,
        private: None,
        question: "Is the brief right?".to_owned(),
        options: vec![AskOption {
            key: "yes".parse().unwrap(),
            text: "Go on".to_owned(),
        }],
        recommend: None,
        default: None,
        reversible: None,
        blocking: None,
        need: Need::ProductDecision,
    });
    let failing = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Failed,
        detail: None,
        url: None,
    });
    let build = turn(Kind::Build, Attempt::Live);
    let mut seq = 1;
    let mut card = Some(bug().0);
    for (command, caller) in [
        (said(32), person(reporter(), PersonRole::Reporter)),
        (said(33), engineer()),
        (asked, build.clone()),
        (failing, build),
    ] {
        card = apply(card, &command, &caller, now(), &mut seq).0;
    }
    card.unwrap()
}

/// What an old line leaves of a card: its role, its decision, when it was closed, the state of its one check, and when its ask of an acceptance was settled.
type Left = (
    Option<Role>,
    Decision,
    Option<Time>,
    Open<CheckState>,
    Option<Time>,
);

/// Returns what the line of the kind `kind` with `payload`, as an older program wrote it for a build's turn, leaves of the card of [`spoken_of`].
fn left(kind: &str, payload: &serde_json::Value) -> Left {
    let line: Event = serde_json::from_value(json!({ "kind": kind, "payload": payload })).unwrap();
    let build = turn(Kind::Build, Attempt::Live);
    let card = fold(Some(spoken_of()), &build, &line).unwrap();
    (
        card.known_role(),
        card.decision,
        card.closed.map(|closed| closed.at),
        card.checks[0].set.state.clone(),
        card.asks[&id(71)]
            .settled
            .as_ref()
            .map(|settled| settled.at),
    )
}

/// An old log, in which a turn cited a person's words, reads as it did: each of its four kinds of line folds into the act of the person whom it cites, though no command writes such a line any longer.
///
/// Scenario: the log of the reporter's bug in intake holds the reporter's comment 32, ada's comment 33, an open ask of an acceptance and the check `lint`, failed. An older program then wrote one line of a build's turn: `card.moved` into waiting to start, `card.accepted`, `card.declined` or `card.moved` into dropped, each citing ada's comment; `card.moved` into dropped citing the reporter's; or `check.waived` citing ada's.
///
/// Expected behavior:
/// - the move into waiting to start and the acceptance leave the card accepted at no brief, and the decline and the move that cites ada leave it declined, each with its ask settled at the line's time;
/// - the move that cites the reporter withdraws the card: it still awaits a decision, and its ask stands open;
/// - each move leaves the card in the role that it names, closed at the line's time in dropped;
/// - the waiver leaves `lint` waived, and nothing else changed.
#[test]
fn an_old_log_in_which_a_turn_cited_a_person_folds_as_it_did() {
    let accepted = Decision::Accepted {
        brief_revision: None,
    };
    let failed = Open::Known(CheckState::Failed);
    let settled = Some(later());
    let (reporters, adas): (CommentId, CommentId) = (id(32), id(33));
    let moved = |to, words| json!({ "from": Role::Intake, "to": to, "cites": words });

    assert_eq!(
        left("card.moved", &moved(Role::WaitingToStart, adas)),
        (
            Some(Role::WaitingToStart),
            accepted,
            None,
            failed.clone(),
            settled
        )
    );
    assert_eq!(
        left("card.accepted", &json!({ "cites": adas })),
        (Some(Role::Intake), accepted, None, failed.clone(), settled)
    );
    assert_eq!(
        left(
            "card.declined",
            &json!({ "cites": adas, "reason": "Nobody reads the export." })
        ),
        (
            Some(Role::Intake),
            Decision::Declined,
            None,
            failed.clone(),
            settled
        )
    );
    assert_eq!(
        left("card.moved", &moved(Role::Dropped, adas)),
        (
            Some(Role::Dropped),
            Decision::Declined,
            settled,
            failed.clone(),
            settled
        )
    );
    assert_eq!(
        left("card.moved", &moved(Role::Dropped, reporters)),
        (
            Some(Role::Dropped),
            Decision::Awaited,
            settled,
            failed,
            None
        )
    );
    assert_eq!(
        left(
            "check.waived",
            &json!({
                "check": "lint",
                "subject": "card",
                "reason": "It runs in the nightly job.",
                "cites": adas,
            })
        ),
        (
            Some(Role::Intake),
            Decision::Awaited,
            None,
            Open::Known(CheckState::Waived),
            None
        )
    );
}
