// SPDX-License-Identifier: Apache-2.0
//! A card that carries a no: a person alone says yes to it, a reopen unsets nothing, and each refusal that tells a turn how to accept says so.

use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Author, Decision, decide, decide_platform};
use wire::Code;
use wire::access::{Kind, Role as PersonRole};
use wire::board::{Accept, Command, Move, PlatformCommand, Reopen, Role, Why};
use wire::log::Event;

use super::{cited_accept, cited_move, commented, turns_decline};
use crate::fixtures::{apply, code_of, decided, engineer, given, now, platform_decided, turn};

/// A reopen unsets nothing: a card that comes back from dropped carries what was decided, by a reopen as by a drag, so after a no a person alone says yes, and a turn citing an engineer's words from before the no is refused on both paths.
///
/// Scenario: ada declines the bug of [`commented`], and the platform's `declined` move takes it into dropped. Ada reopens one copy and drags another back into intake. On each, a build's turn cites ada's comment 33 to accept the card, by a move into waiting to start and by `accept`; then ada accepts it.
///
/// Expected behavior:
/// - each card is in intake and still declined;
/// - the turn is refused `person_acceptance` by the move and `person_only` by `accept`, on both;
/// - ada's `accept` writes `card.accepted` and folds into a card accepted at no brief, on both.
#[test]
fn a_reopen_unsets_nothing_so_a_turn_never_accepts_a_card_back_from_a_no() {
    let mut seq = 10;
    let declined = apply(
        Some(commented()),
        &turns_decline(None),
        &engineer(),
        now(),
        &mut seq,
    )
    .0
    .unwrap();
    let dropped = platform_decided(&declined, Role::Dropped, Why::Declined)
        .unwrap()
        .1;
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let back = Command::Move(Move {
        to: Role::Intake,
        cites: None,
    });
    let cards = [reopen, back].map(|command| {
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
    let build = turn(Kind::Build, Attempt::Live);
    let by = Author::Person(PersonRole::Engineer);
    let yes = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });

    let met: Vec<_> = cards
        .iter()
        .map(|card| {
            (
                (card.known_role(), card.decision),
                decided(card, &cited_move(Role::WaitingToStart, 33), &build, by).err(),
                decided(card, &cited_accept(33), &build, by).err(),
                decided(card, &yes, &engineer(), by).map(|(events, folded)| {
                    let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
                    (kinds, folded.decision)
                }),
            )
        })
        .collect();

    let after = (
        (Some(Role::Intake), Decision::Declined),
        Some(Code::PersonAcceptance),
        Some(Code::PersonOnly),
        Ok((
            vec!["card.accepted"],
            Decision::Accepted {
                brief_revision: None,
            },
        )),
    );
    assert_eq!(met, [after.clone(), after]);
}

/// Each refusal that tells a turn how to accept a card is true whatever was decided: on a card that an engineer declined, a person alone accepts it.
///
/// Scenario: ada declines the bug of [`commented`], which stays in intake. A build's turn accepts it citing no one, by `accept` and by a move into waiting to start; the platform moves it into waiting to start for `accepted`.
///
/// Expected behavior:
/// - the turn's `accept` is refused `person_only`, its move `person_acceptance` and the platform's move `before_acceptance`, each with a sentence that says that a person alone accepts a card that an engineer declined.
#[test]
fn each_refusal_that_tells_a_turn_how_to_accept_says_a_person_accepts_after_a_no() {
    let mut seq = 10;
    let declined = apply(
        Some(commented()),
        &turns_decline(None),
        &engineer(),
        now(),
        &mut seq,
    )
    .0
    .unwrap();
    let build = turn(Kind::Build, Attempt::Live);
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });
    let start = Command::Move(Move {
        to: Role::WaitingToStart,
        cites: None,
    });
    let turns = [accept, start].map(|command| {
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
                "Only a person may accept a card, or a turn that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it."
                    .to_owned()
            ),
            (
                Code::PersonAcceptance,
                "A move into waiting to start accepts the card, which only a person does, or an agent that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it."
                    .to_owned()
            ),
        ]
    );
    assert_eq!(
        (code_of(&platforms), platforms.to_string()),
        (
            Code::BeforeAcceptance,
            "The card carries no yes for the platform to follow into waiting to start: a person accepts it, or a turn that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it."
                .to_owned()
        )
    );
}
