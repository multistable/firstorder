// SPDX-License-Identifier: Apache-2.0
//! What owning a card lets its owner do: withdraw it, as its reporter may, for as long as they own it, and nothing that is an engineer's.

use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Author, Card, Decision, Given, decide};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, ActorId, CardMoved, Close, Closing, Command, Comment, Decline, Grounds, Move, Role,
    SetOwner,
};
use wire::log::Event;
use wire::{Code, Open};

use super::to;
use crate::fixtures::{
    ada, apply, bug, code_of, decided, engineer, given, grace, id, in_role, now, person, reporter,
    steward, turn,
};

/// Returns `actor` at the page, whose role is reporter, so that they count as no engineer.
fn no_engineer(actor: ActorId) -> Caller {
    person(actor, PersonRole::Reporter)
}

/// Returns the bug that the reporter reported, given by ada to each of `owners` in turn, with the comment 34 of the steward.
fn owned_by(owners: &[ActorId]) -> Card {
    let mut seq = 1;
    let said = Command::Comment(Comment {
        comment: id(34),
        body: "Drop it.".to_owned(),
        to: None,
        private: None,
        reply_to: None,
    });
    let commented = apply(
        Some(bug().0),
        &said,
        &no_engineer(steward()),
        now(),
        &mut seq,
    );
    let card = owners.iter().fold(commented.0, |card, owner| {
        let set = Command::SetOwner(SetOwner { owner: *owner });
        apply(card, &set, &engineer(), now(), &mut seq).0
    });
    card.unwrap()
}

/// Returns a move into dropped that cites the steward's comment.
fn citing_the_steward() -> Command {
    Command::Move(Move {
        to: Role::Dropped,
        cites: Some(id(34)),
    })
}

/// Returns a decline, citing nothing.
fn decline() -> Command {
    Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        cites: None,
        reason: "Not needed any more.".to_owned(),
    })
}

/// Returns `card.moved` from `from` into dropped, on `grounds`.
fn dropped(from: Role, grounds: Grounds) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(Role::Dropped),
        grounds,
    })
}

/// Returns what `command` by `caller` writes on `card`, and the decision that the card then holds, or the code of its refusal; words that it cites are a person's whose role is reporter.
fn met(card: &Card, command: &Command, caller: &Caller) -> Result<(Vec<Event>, Decision), Code> {
    decided(card, command, caller, Author::Person(PersonRole::Reporter))
        .map(|(events, folded)| (events, folded.decision))
}

/// A card's owner withdraws it as its reporter may, by their own move into dropped from any role, or by a turn's that cites their words, and no more: by owning a card nobody closes it, accepts it, declines it or moves it anywhere else, and their laptop does not withdraw it for them.
///
/// Scenario: ada gives the reporter's bug to the steward, who is no engineer. The steward drags it into dropped, from intake and from working, and a build's turn moves it there from intake citing their comment; the reporter, who owns it no more, drags it into dropped. The steward then closes it as answered, accepts it and declines it, and drags it into waiting to start, into working and into done; and their laptop drags it into dropped.
///
/// Expected behavior:
/// - each move into dropped by the steward, by the turn and by the reporter writes `card.moved` alone, on the mover's own grounds or on the comment, and the card still awaits a decision;
/// - each other act of the steward's is refused `not_yours`;
/// - the laptop is refused `person_only`.
#[test]
fn an_owner_withdraws_a_card_and_neither_closes_accepts_nor_declines_it_by_owning() {
    let card = owned_by(&[steward()]);
    let working = in_role(&card, Role::Working);
    let owner = no_engineer(steward());
    let build = turn(Kind::Build, Attempt::Live);
    let laptop = Caller::Laptop {
        actor: steward(),
        role: PersonRole::Reporter,
    };
    let withdrawn = |from, grounds| Ok((vec![dropped(from, grounds)], Decision::Awaited));

    let withdrawals = [
        met(&card, &to(Role::Dropped), &owner),
        met(&working, &to(Role::Dropped), &owner),
        met(&card, &citing_the_steward(), &build),
        met(&card, &to(Role::Dropped), &no_engineer(reporter())),
    ];
    let engineers = [
        Command::Close(Close {
            how: Closing::Answer,
            words: None,
        }),
        Command::Accept(Accept {
            brief_revision: NonZeroU32::MIN,
            cites: None,
        }),
        decline(),
        to(Role::WaitingToStart),
        to(Role::Working),
        to(Role::Done),
    ];

    assert_eq!(
        withdrawals,
        [
            withdrawn(Role::Intake, Grounds::Own),
            withdrawn(Role::Working, Grounds::Own),
            withdrawn(Role::Intake, Grounds::Cited(id(34))),
            withdrawn(Role::Intake, Grounds::Own),
        ]
    );
    for command in engineers {
        assert_eq!(
            met(&card, &command, &owner),
            Err(Code::NotYours),
            "{command:?}"
        );
    }
    assert_eq!(
        met(&card, &to(Role::Dropped), &laptop),
        Err(Code::PersonOnly)
    );
}

/// Once a card is given to another, the withdrawal is the new owner's: whoever owned it before, and did not report it, is refused, by themselves and by a turn that cites them, or, where they are an engineer, declines it by the same move.
///
/// Scenario: ada gives the reporter's bug to the steward, then to herself, and then to grace, who is an engineer. The steward drags it into dropped, and a build's turn moves it there citing their comment; ada drags it into dropped; grace drags it into dropped, and declines it; and her laptop drags it there from working, whence any other engineer's laptop may.
///
/// Expected behavior:
/// - the steward is refused `not_yours`, and the turn `not_the_reporter`, each by a sentence that names the card's reporter and its owner as those who may;
/// - ada's drag writes `card.moved`, and the card is declined;
/// - grace's drag writes `card.moved`, and the card still awaits a decision; her `decline` leaves it declined;
/// - her laptop is refused `person_only`.
#[test]
fn a_card_given_to_another_is_the_new_owners_to_withdraw_and_no_more_the_formers() {
    let card = owned_by(&[steward(), ada(), grace()]);
    let graces = person(grace(), PersonRole::Engineer);
    let refusal = |command: &Command, caller: &Caller| {
        let facts = Given {
            cited: Some(Author::Person(PersonRole::Reporter)),
            ..given()
        };
        let refused = decide(Some(&card), command, caller, &facts, now()).unwrap_err();
        (code_of(&refused), refused.to_string())
    };
    let moved = |decision| Ok((vec![dropped(Role::Intake, Grounds::Own)], decision));

    assert_eq!(
        refusal(&to(Role::Dropped), &no_engineer(steward())),
        (
            Code::NotYours,
            "A person who is no engineer may only withdraw a card that they reported or own, by a move into dropped: this move from intake into dropped is an engineer's.".to_owned()
        )
    );
    assert_eq!(
        refusal(
            &citing_the_steward(),
            &turn(Kind::Build, Attempt::Live)
        ),
        (
            Code::NotTheReporter,
            "The cited words are neither the reporter's nor the owner's of the card, and only theirs drop it.".to_owned()
        )
    );
    assert_eq!(
        met(&card, &to(Role::Dropped), &engineer()),
        moved(Decision::Declined)
    );
    assert_eq!(
        met(&card, &to(Role::Dropped), &graces),
        moved(Decision::Awaited)
    );
    assert_eq!(
        met(&card, &decline(), &graces).map(|(_, decision)| decision),
        Ok(Decision::Declined)
    );
    assert_eq!(
        met(
            &in_role(&card, Role::Working),
            &to(Role::Dropped),
            &Caller::Laptop {
                actor: grace(),
                role: PersonRole::Engineer,
            },
        ),
        Err(Code::PersonOnly)
    );
}
