// SPDX-License-Identifier: Apache-2.0
//! Setting a card's owner: who may set it, whom it may name, and that it changes the owner alone.

use firstorder_board_domain::{Author, Card, decide};
use wire::Code;
use wire::access::{Caller, Role as PersonRole};
use wire::board::{ActorId, CardOwnerSet, Close, Closing, Command, SetOwner};
use wire::log::Event;

use crate::fixtures::{
    ada, apply, bug, code_of, decided, engineer, given, grace, id, now, person, reporter, steward,
};

/// A guest, who may own no card.
fn guest() -> ActorId {
    id(8)
}

/// Returns the command that gives a card to `owner`.
fn set_owner(owner: ActorId) -> Command {
    Command::SetOwner(SetOwner { owner })
}

/// Returns the code and the sentence of the refusal that `caller` meets when they give `card` to `owner`.
fn refused(card: &Card, owner: ActorId, caller: &Caller) -> (Code, String) {
    let refusal = decide(Some(card), &set_owner(owner), caller, &given(), now()).unwrap_err();
    (code_of(&refusal), refusal.to_string())
}

/// An engineer, or their laptop, gives a card to a person who may own one, in place of its owner, and nothing else of the card changes; a closed card's owner is set as an open one's is.
///
/// Scenario: ada at the page gives the reporter's bug to grace; grace's laptop then gives it to the steward, who sends nothing and answers for no work; and ada gives the bug to grace once it is closed as answered.
///
/// Expected behavior:
/// - each writes `card.owner_set` alone, which names the new owner and no one else;
/// - each folds into the card as it was, but for its owner and one revision more.
#[test]
fn an_engineer_sets_a_cards_owner_and_changes_nothing_else_of_it() {
    let (open, _) = bug();
    let answered = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });
    let (closed, _) = apply(Some(open.clone()), &answered, &engineer(), now(), &mut 10);
    let graces = Caller::Laptop {
        actor: grace(),
        role: PersonRole::Engineer,
    };

    for (card, caller, owner) in [
        (open.clone(), engineer(), grace()),
        (open, graces, steward()),
        (closed.unwrap(), engineer(), grace()),
    ] {
        let by = Author::Person(PersonRole::Engineer);
        let (written, after) = decided(&card, &set_owner(owner), &caller, by).unwrap();

        assert_eq!(written, [Event::CardOwnerSet(CardOwnerSet { owner })]);
        assert_eq!(
            after,
            Card {
                owner,
                revision: card.revision.checked_add(1).unwrap(),
                ..card
            }
        );
    }
}

/// A card's owner does not pass it on by being its owner, whomever they name: only an engineer sets who owns a card.
///
/// Scenario: the reporter, who owns the bug, gives it to grace, who may own it, and to a guest, who may not.
///
/// Expected behavior:
/// - each is refused `not_yours`, by a sentence that names the act and where its callers are listed.
#[test]
fn a_cards_owner_does_not_pass_it_on() {
    let (card, _) = bug();
    let owner = person(reporter(), PersonRole::Reporter);

    assert_eq!(card.owner, reporter());
    for named in [grace(), guest()] {
        assert_eq!(
            refused(&card, named, &owner),
            (
                Code::NotYours,
                "This caller may not set a card's owner: the command table of docs/spec/board.md gives it to others.".to_owned()
            )
        );
    }
}

/// A card is given to no one who may not own a card on its board, though they own it already.
///
/// Scenario: ada gives the reporter's bug to a guest; and gives to the guest the bug that the guest owned before the policy said that they may own none.
///
/// Expected behavior:
/// - each is refused `not_an_owner`, by a sentence that names the board.
#[test]
fn a_card_is_given_to_no_one_who_may_not_own_it() {
    let (reporters, _) = bug();
    let guests = Card {
        owner: guest(),
        ..reporters.clone()
    };

    for card in [reporters, guests] {
        assert_eq!(
            refused(&card, guest(), &engineer()),
            (
                Code::NotAnOwner,
                "The actor may not own a card on the board `fo`.".to_owned()
            )
        );
    }
}

/// A card is given to its owner once: a set that names who owns it already writes nothing.
///
/// Scenario: ada gives the bug to herself, and then again.
///
/// Expected behavior:
/// - the second is refused `duplicate`, by a sentence that says that the owner is this one already.
#[test]
fn a_card_is_given_to_its_owner_once() {
    let mine = set_owner(ada());
    let (card, _) = apply(Some(bug().0), &mine, &engineer(), now(), &mut 10);

    assert_eq!(
        refused(&card.unwrap(), ada(), &engineer()),
        (
            Code::Duplicate,
            "The card's owner is this one already.".to_owned()
        )
    );
}
