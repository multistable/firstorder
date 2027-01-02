// SPDX-License-Identifier: Apache-2.0
//! The folds of a card's consults: each stands from the line that asks it until it is answered, goes unanswered or the card is closed, and nothing makes it stand again.

use std::collections::BTreeMap;

use firstorder_board_domain::{Attempt, Card, Consult, ConsultSettled, ConsultSettling, evolve};
use wire::access::{Caller, Kind};
use wire::board::{
    Addressee, AskKind, AskPut, AskWithdrawn, CardClosed, CardMoved, CardReopened, Closing,
    CommentAdded, CommentWithdrawn, ConsultAsked, ConsultUnanswered, Grounds, HandoverGiven, Need,
    Role, UnansweredWhy,
};
use wire::log::Event;
use wire::{Open, Time};

use super::{card, fold, later};
use crate::fixtures::{at, engineer, entry, id, turn};

/// The time of the line that settles a consult in these tests, two hours after it was asked.
fn settled_at() -> Time {
    at("2026-12-19T15:00:00Z")
}

/// Returns the line by which a build asks the consult 70.
fn asked() -> Event {
    Event::ConsultAsked(ConsultAsked {
        consult: id(70),
        question: "Is there a policy with no end date?".to_owned(),
    })
}

/// Returns the line by which the consult numbered `n` goes unanswered, since its investigation ended.
fn unanswered(n: u128) -> Event {
    Event::ConsultUnanswered(ConsultUnanswered {
        consult: id(n),
        why: Open::Known(UnansweredWhy::TurnEnded),
    })
}

/// Returns the consult 70 of a card as [`asked`] asks it, settled as `how` says at [`settled_at`].
fn held(how: Option<ConsultSettling>) -> BTreeMap<wire::board::ConsultId, Consult> {
    let consult = Consult {
        asker: id(50),
        at: later(),
        question: "Is there a policy with no end date?".to_owned(),
        settled: how.map(|how| ConsultSettled {
            at: settled_at(),
            how,
        }),
    };
    BTreeMap::from([(id(70), consult)])
}

/// Returns the card in working on which the consult 70 stands.
fn standing() -> Card {
    let working = Card {
        role: Open::Known(Role::Working),
        ..card()
    };
    fold(Some(working), &turn(Kind::Build, Attempt::Live), &asked()).unwrap()
}

/// Returns `card` once each of `events` is folded into it, by `caller`, at [`settled_at`].
fn then(card: Card, caller: &Caller, events: &[Event]) -> Card {
    events.iter().fold(card, |card, event| {
        evolve(Some(card), &entry(3, caller, settled_at(), event)).unwrap()
    })
}

/// A consult stands on its card, with what it asks, who asked it and when, until the program says that it goes unanswered, which keeps why and when; a line about a consult that the card does not hold settles none.
///
/// Scenario: a build's turn asks a card the consult 70, at one; the program says that the consult 71 goes unanswered, and then that 70 does, since its investigation ended, at three.
///
/// Expected behavior:
/// - after the first and the second line, the card holds the consult, asked by the build's actor at one, and it stands;
/// - after the third, it stands no more: it went unanswered at three, since the turn ended.
#[test]
fn a_consult_stands_until_it_goes_unanswered() {
    let program = Caller::Platform { actor: id(70) };
    let first = standing();
    let other = then(first.clone(), &program, &[unanswered(71)]);
    let settled = then(other.clone(), &program, &[unanswered(70)]);

    for card in [&first, &other] {
        assert_eq!(card.consults, held(None));
        assert_eq!(card.standing_consult(), Some(id(70)));
    }
    let why = Open::Known(UnansweredWhy::TurnEnded);
    assert_eq!(
        settled.consults,
        held(Some(ConsultSettling::Unanswered { why }))
    );
    assert_eq!(settled.standing_consult(), None);
}

/// A consult that a hand-over answered keeps the comment that answers it, and when, and nothing settles it a second time: not the withdrawal of that comment, nor its card's close. A hand-over that names a consult which the card does not hold settles none.
///
/// Scenario: on a card where the consult 70 stands, an investigation's turn answers the consult 71 by the comment 90, and then 70 by it, at three; the same turn withdraws the comment, the program says that 70 goes unanswered, and an engineer closes the card.
///
/// Expected behavior:
/// - after the first, the consult stands as it did;
/// - after the second, it stands no more: the comment 90 answered it, at three;
/// - after the last three it is as it was.
#[test]
fn a_consult_that_was_answered_names_its_comment_and_stays_answered() {
    let investigation = turn(Kind::Investigate, Attempt::Live);
    let answers = |n| {
        Event::HandoverGiven(HandoverGiven {
            consult: id(n),
            comment: id(90),
        })
    };
    let withdraws = Event::CommentWithdrawn(CommentWithdrawn { comment: id(90) });
    let close = Event::CardClosed(CardClosed {
        how: Open::Known(Closing::Answer),
        words: None,
    });

    let other = then(standing(), &investigation, &[answers(71)]);
    let answered = then(other.clone(), &investigation, &[answers(70)]);
    let after = then(
        answered.clone(),
        &engineer(),
        &[withdraws, unanswered(70), close],
    );

    assert_eq!(other.consults, held(None));
    for card in [answered, after] {
        let how = ConsultSettling::Answered { comment: id(90) };
        assert_eq!(card.consults, held(Some(how)));
        assert_eq!(card.standing_consult(), None);
    }
}

/// The answer to a consult is held for as long as the ask that holds its comment is open, and no longer: a pass settles that ask, as its withdrawal does, and another ask of the card's holds no answer.
///
/// Scenario: on a card where the consult 70 stands, an investigation's turn answers it by the comment 90. On another such card the ask 90, of the kind `held`, is put before it, as the comment is held; on that one an engineer then passes the comment on, by the comment 91; or withdraws the ask; or the comment 92 is held too, by an ask of its own, and the first is passed on.
///
/// Expected behavior:
/// - the answer that no ask holds is not held, and neither is a consult that stands;
/// - with the ask, the answer to the consult 70 is held;
/// - passed on or let go, it is held no more, the other ask open or not.
#[test]
fn an_answer_is_held_until_its_ask_is_settled() {
    let investigation = turn(Kind::Investigate, Attempt::Live);
    let holds = |n| {
        Event::AskPut(AskPut {
            ask: id(n),
            kind: Open::Known(AskKind::Held),
            to: Open::Known(Addressee::Engineer),
            private: true,
            held_for: None,
            question: "There is one, of March.".to_owned(),
            options: Vec::new(),
            recommend: None,
            default: None,
            reversible: false,
            blocking: true,
            need: Open::Known(Need::Governance),
        })
    };
    let answers = Event::HandoverGiven(HandoverGiven {
        consult: id(70),
        comment: id(90),
    });
    let passes = Event::CommentAdded(CommentAdded {
        comment: id(91),
        reply_to: None,
        to: Open::Known(Addressee::Everyone),
        private: false,
        held_for: None,
        passes: Some(id(90)),
        body: "There is one.".to_owned(),
    });
    let withdraws = Event::AskWithdrawn(AskWithdrawn {
        ask: id(90),
        reason: "It is for nobody else.".to_owned(),
    });

    let open = then(standing(), &investigation, std::slice::from_ref(&answers));
    let waits = then(standing(), &investigation, &[holds(90), answers]);
    let let_go = [
        vec![passes.clone()],
        vec![withdraws],
        vec![holds(92), passes],
    ]
    .map(|events| then(waits.clone(), &engineer(), &events).held_answers());

    assert_eq!(standing().held_answers(), []);
    assert_eq!(open.held_answers(), []);
    assert_eq!(waits.held_answers(), [id(70)]);
    assert_eq!(let_go, [vec![], vec![], vec![]]);
}

/// A consult that stands as its card closes dies with it: nothing makes it stand again, not even the card's being opened again, and nothing settles it a second time.
///
/// Scenario: an engineer closes the card on which the consult 70 stands, as answered; and, of another such card, moves it into dropped. Each is then opened again, and the program says after that that the consult goes unanswered.
///
/// Expected behavior:
/// - after the close and after the move, the consult is settled by its card's close, at that line's time;
/// - after each later line it is as it was.
#[test]
fn a_consult_dies_with_its_card_and_no_reopen_revives_it() {
    let close = Event::CardClosed(CardClosed {
        how: Open::Known(Closing::Answer),
        words: None,
    });
    let drop = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Working),
        to: Open::Known(Role::Dropped),
        grounds: Grounds::Own,
    });
    let reopen = Event::CardReopened(CardReopened {
        reason: "It came back.".to_owned(),
    });

    for closing in [close, drop] {
        let closed = then(standing(), &engineer(), std::slice::from_ref(&closing));
        let again = then(
            closed.clone(),
            &engineer(),
            &[reopen.clone(), unanswered(70)],
        );

        for card in [closed, again] {
            assert_eq!(
                card.consults,
                held(Some(ConsultSettling::CardClosed)),
                "{closing:?}"
            );
            assert_eq!(card.standing_consult(), None, "{closing:?}");
        }
    }
}
