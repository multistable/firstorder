// SPDX-License-Identifier: Apache-2.0
//! What owning a card lets its owner do: withdraw it, as its reporter may, for as long as they own it, and nothing that is an engineer's.

use std::num::NonZeroU32;

use firstorder_board_domain::{Card, Decision, decide};
use wire::access::{Caller, Role as PersonRole};
use wire::board::{
    Accept, ActorId, CardMoved, Close, Closing, Command, Decline, Grounds, Role, SetOwner,
};
use wire::log::Event;
use wire::{Code, Open};

use super::to;
use crate::fixtures::{
    ada, apply, bug, code_of, decided, engineer, given, grace, in_role, now, person, reporter,
    steward,
};

/// Returns `actor` at the page, whose role is reporter, so that they count as no engineer.
fn no_engineer(actor: ActorId) -> Caller {
    person(actor, PersonRole::Reporter)
}

/// Returns the bug that the reporter reported, given by ada to each of `owners` in turn.
fn owned_by(owners: &[ActorId]) -> Card {
    let mut seq = 1;
    owners.iter().fold(bug().0, |card, owner| {
        let set = Command::SetOwner(SetOwner { owner: *owner });
        let given = apply(Some(card), &set, &engineer(), now(), &mut seq);
        given.0.unwrap()
    })
}

/// Returns a decline.
fn decline() -> Command {
    Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        reason: "Not needed any more.".to_owned(),
    })
}

/// Returns `card.moved` from `from` into dropped, on the mover's own grounds.
fn dropped(from: Role) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(Role::Dropped),
        grounds: Grounds::Own,
    })
}

/// Returns what `command` by `caller` writes on `card`, and the decision that the card then holds, or the code of its refusal.
fn met(card: &Card, command: &Command, caller: &Caller) -> Result<(Vec<Event>, Decision), Code> {
    decided(card, command, caller).map(|(events, folded)| (events, folded.decision))
}

/// A card's owner withdraws it as its reporter may, by their own move into dropped from any role, and no more: by owning a card nobody closes it, accepts it, declines it or moves it anywhere else, and their laptop does not withdraw it for them.
///
/// Scenario: ada gives the reporter's bug to the steward, who is no engineer. The steward drags it into dropped, from intake and from working; the reporter, who owns it no more, drags it into dropped. The steward then closes it as answered, accepts it and declines it, and drags it into waiting to start, into working and into done; and their laptop drags it into dropped.
///
/// Expected behavior:
/// - each move into dropped by the steward and by the reporter writes `card.moved` alone, on the mover's own grounds, and the card still awaits a decision;
/// - each other act of the steward's is refused `not_yours`;
/// - the laptop is refused `person_only`.
#[test]
fn an_owner_withdraws_a_card_and_neither_closes_accepts_nor_declines_it_by_owning() {
    let card = owned_by(&[steward()]);
    let working = in_role(&card, Role::Working);
    let owner = no_engineer(steward());
    let laptop = Caller::Laptop {
        actor: steward(),
        role: PersonRole::Reporter,
    };
    let withdrawn = |from| Ok((vec![dropped(from)], Decision::Awaited));

    let withdrawals = [
        met(&card, &to(Role::Dropped), &owner),
        met(&working, &to(Role::Dropped), &owner),
        met(&card, &to(Role::Dropped), &no_engineer(reporter())),
    ];
    let engineers = [
        Command::Close(Close {
            how: Closing::Answer,
            words: None,
        }),
        Command::Accept(Accept {
            brief_revision: NonZeroU32::MIN,
        }),
        decline(),
        to(Role::WaitingToStart),
        to(Role::Working),
        to(Role::Done),
    ];

    assert_eq!(
        withdrawals,
        [
            withdrawn(Role::Intake),
            withdrawn(Role::Working),
            withdrawn(Role::Intake),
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

/// Once a card is given to another, the withdrawal is the new owner's: whoever owned it before, and did not report it, is refused, or, where they are an engineer, declines it by the same move.
///
/// Scenario: ada gives the reporter's bug to the steward, then to herself, and then to grace, who is an engineer. The steward drags it into dropped; ada drags it into dropped; grace drags it into dropped, and declines it; and her laptop drags it there from working, whence any other engineer's laptop may.
///
/// Expected behavior:
/// - the steward is refused `not_yours`, by a sentence that says that only who reported or owns the card withdraws it;
/// - ada's drag writes `card.moved`, and the card is declined;
/// - grace's drag writes `card.moved`, and the card still awaits a decision; her `decline` leaves it declined;
/// - her laptop is refused `person_only`.
#[test]
fn a_card_given_to_another_is_the_new_owners_to_withdraw_and_no_more_the_formers() {
    let card = owned_by(&[steward(), ada(), grace()]);
    let graces = person(grace(), PersonRole::Engineer);
    let moved = |decision| Ok((vec![dropped(Role::Intake)], decision));

    let refused = decide(
        Some(&card),
        &to(Role::Dropped),
        &no_engineer(steward()),
        &given(),
        now(),
    )
    .unwrap_err();

    assert_eq!(
        (code_of(&refused), refused.to_string()),
        (
            Code::NotYours,
            "A person who is no engineer may only withdraw a card that they reported or own, by a move into dropped: this move from intake into dropped is an engineer's.".to_owned()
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
