// SPDX-License-Identifier: Apache-2.0
//! A card that carries a no: a reopen unsets nothing, and each refusal of a yes that no person gives says that a person accepts.

use firstorder_board_domain::{Attempt, Decision, decide, decide_platform};
use wire::Code;
use wire::access::Kind;
use wire::board::{Command, PlatformCommand, Reopen, Role, Why};
use wire::log::Event;

use super::{accept, decline};
use crate::acts::to;
use crate::fixtures::{apply, bug, code_of, decided, engineer, given, now, platform_decided, turn};

/// A reopen unsets nothing: a card that comes back from dropped carries what was decided, by a reopen as by a drag, and an engineer's yes then counts as on any other card.
///
/// Scenario: ada declines the bug in intake, and the platform's `declined` move takes it into dropped. Ada reopens one copy and drags another back into intake, and then accepts each.
///
/// Expected behavior:
/// - each card is in intake and still declined;
/// - ada's `accept` writes `card.accepted` and folds into a card accepted at no brief, on both.
#[test]
fn a_reopen_unsets_nothing_so_a_card_back_from_a_no_is_still_declined() {
    let mut seq = 10;
    let declined = apply(Some(bug().0), &decline(), &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let dropped = platform_decided(&declined, Role::Dropped, Why::Declined)
        .unwrap()
        .1;
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let cards = [reopen, to(Role::Intake)].map(|command| {
        apply(
            Some(dropped.clone()),
            &command,
            &engineer(),
            now(),
            &mut seq,
        )
        .0
        .unwrap()
    });

    let met: Vec<_> = cards
        .iter()
        .map(|card| {
            (
                (card.known_role(), card.decision),
                decided(card, &accept(), &engineer()).map(|(events, folded)| {
                    let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
                    (kinds, folded.decision)
                }),
            )
        })
        .collect();

    let after = (
        (Some(Role::Intake), Decision::Declined),
        Ok((
            vec!["card.accepted"],
            Decision::Accepted {
                brief_revision: None,
            },
        )),
    );
    assert_eq!(met, [after.clone(), after]);
}

/// Each refusal of a yes that no person gives says that a person accepts a card, and it is as true of a card that an engineer declined.
///
/// Scenario: ada declines the bug, which stays in intake. A build's turn accepts it, by `accept` and by a move into waiting to start; the platform moves it into waiting to start for `accepted`.
///
/// Expected behavior:
/// - the turn's `accept` is refused `person_only`, its move `person_acceptance` and the platform's move `before_acceptance`, each with a sentence that says that a person accepts a card.
#[test]
fn each_refusal_of_a_yes_that_no_person_gives_says_that_a_person_accepts() {
    let mut seq = 10;
    let declined = apply(Some(bug().0), &decline(), &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let build = turn(Kind::Build, Attempt::Live);
    let turns = [accept(), to(Role::WaitingToStart)].map(|command| {
        let refused = decide(Some(&declined), &command, &build, &given(), now()).unwrap_err();
        (code_of(&refused), refused.to_string())
    });
    let platforms = decide_platform(
        &declined,
        &PlatformCommand::Move {
            to: Role::WaitingToStart,
            why: Why::Accepted,
        },
        &given(),
    )
    .unwrap_err();

    assert_eq!(
        turns,
        [
            (
                Code::PersonOnly,
                "Only a person may accept a card, never an agent.".to_owned()
            ),
            (
                Code::PersonAcceptance,
                "A person moves a card into waiting to start, never an agent: out of a role that waits for a yes, that move accepts it."
                    .to_owned()
            ),
        ]
    );
    assert_eq!(
        (code_of(&platforms), platforms.to_string()),
        (
            Code::BeforeAcceptance,
            "The card carries no yes for the platform to follow into waiting to start: a person accepts it."
                .to_owned()
        )
    );
}
