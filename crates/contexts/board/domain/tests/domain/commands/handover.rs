// SPDX-License-Identifier: Apache-2.0
//! A hand-over: an investigation's turn answers the consult that stands on its card, once, by a comment that is kept as any comment of that turn's is. Who else is refused it is the command table's, and its columns are `table`'s to hold.

use firstorder_board_domain::{Attempt, Card, Given, MayRead, decide, evolve};
use wire::access::{Caller, Classification, Kind};
use wire::board::{
    Addressee, AskKind, AskPut, Assignment, CardAssigned, CardClosed, Closing, Command,
    CommentAdded, ConsultUnanswered, Handover, HandoverGiven, HeldFor, Need, Role, UnansweredWhy,
};
use wire::log::Event;
use wire::{Code, NO_CONSULT_STANDS};

use crate::fixtures::{
    INTERNAL_ALONE, ada, bug, code_of, consulted, engineer, entry, given, id, in_role, now, turn,
};
use crate::table::marked;

/// The answer of these tests, which names a customer.
const ANSWER: &str = "Two exports do, both of Example's.";

/// Returns an investigation's live turn on the card of the tests.
fn investigation() -> Caller {
    turn(Kind::Investigate, Attempt::Live)
}

/// Returns the hand-over that answers by the comment numbered `n` with the words `text`.
fn handover(n: u128, text: &str) -> Command {
    Command::Handover(Handover {
        comment: id(n),
        text: text.to_owned(),
    })
}

/// Returns the given facts where an investigation may read the data `investigate`, and a build internal data alone.
fn reading(investigate: Classification) -> Given {
    Given {
        may_read: MayRead {
            investigate,
            ..INTERNAL_ALONE
        },
        ..given()
    }
}

/// Returns what `command`, sent by an investigation's live turn to `card`, writes under `given`; or the code of its refusal, its finer cause where it gives one, and its sentence.
fn met(
    card: &Card,
    command: &Command,
    given: &Given,
) -> Result<Vec<Event>, (Code, Option<String>, String)> {
    decide(Some(card), command, &investigation(), given, now())
        .map(|written| written.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| {
            let cause = refusal.reason().map(str::to_owned);
            (code_of(&refusal), cause, refusal.to_string())
        })
}

/// Returns `card` once `event`, by `caller`, is folded into it.
fn after(card: Card, caller: &Caller, event: &Event) -> Card {
    evolve(Some(card), &entry(40, caller, now(), event)).unwrap()
}

/// A hand-over writes its answer as a comment for everyone on the card, kept as any comment of that turn's is, and that the comment answers the consult: as it was written where the turn's kind may read no private data, and else held for the card's engineer, whose ask says that the card waits on it.
///
/// Scenario: a build asked the bug, in working, the consult 70, and the bug has no engineer. An investigation's turn answers it by the comment 90: where the policy lets an investigation read internal data alone, and where it lets it read private data.
///
/// Expected behavior:
/// - the first writes the comment, for everyone and not private, with the words as they were sent;
/// - the second writes the same words private and for the card's engineer, as meant for everyone; then ada as its engineer, by the round robin; then the ask of the kind `held`, of the comment's id, which holds the words, waits for the engineer and is blocking;
/// - last of its lines, each writes that the comment 90 answers the consult 70, and nothing of the words.
#[test]
fn a_hand_over_is_kept_as_a_comment_of_its_turn_is() {
    let card = consulted(in_role(&bug().0, Role::Working), 70);
    let answer = handover(90, ANSWER);

    let open = met(&card, &answer, &reading(Classification::Internal));
    let held = met(&card, &answer, &reading(Classification::Restricted));

    let comment = CommentAdded {
        comment: id(90),
        reply_to: None,
        to: Addressee::Everyone.into(),
        private: false,
        held_for: None,
        passes: None,
        body: ANSWER.to_owned(),
    };
    let meant = Some(HeldFor {
        to: Addressee::Everyone.into(),
        private: false,
    });
    let answered = Event::HandoverGiven(HandoverGiven {
        consult: id(70),
        comment: id(90),
    });
    assert_eq!(
        open,
        Ok(vec![Event::CommentAdded(comment.clone()), answered.clone()])
    );
    assert_eq!(
        held,
        Ok(vec![
            Event::CommentAdded(CommentAdded {
                to: Addressee::Engineer.into(),
                private: true,
                held_for: meant.clone(),
                ..comment
            }),
            Event::CardAssigned(CardAssigned {
                engineer: ada(),
                how: Assignment::RoundRobin.into(),
            }),
            Event::AskPut(AskPut {
                ask: id(90),
                kind: AskKind::Held.into(),
                to: Addressee::Engineer.into(),
                private: true,
                held_for: meant,
                question: ANSWER.to_owned(),
                options: Vec::new(),
                recommend: None,
                default: None,
                reversible: false,
                blocking: true,
                need: Need::Governance.into(),
            }),
            answered,
        ])
    );
}

/// A hand-over on a card where no consult stands is refused for that alone, whatever else is wrong with it: one that was asked is answered once, and one that went unanswered, or whose card was closed, is answered no more. A build may then ask its next, which is answered as any is.
///
/// Scenario: an investigation's turn hands over on the bug, in working, where nothing was asked; where the consult 70 was answered by the comment 90; where the program said that it goes unanswered; and where an engineer closed the card while it stood. Each time it sends the answer, under a comment's id that is new, and no words under the one that the card has where it has one. Last, a build asks the answered card the consult 71, and the turn hands over again.
///
/// Expected behavior:
/// - each of the first eight is refused `already_settled`, for the reason `no_consult_stands`, in the sentence that this test writes out;
/// - the last is written, and answers 71.
#[test]
fn a_hand_over_with_no_consult_standing_is_refused_for_that_alone() {
    let given = reading(Classification::Internal);
    let never_asked = in_role(&bug().0, Role::Working);
    let standing = consulted(never_asked.clone(), 70);
    let answer = handover(90, ANSWER);
    let answered = met(&standing, &answer, &given).unwrap();
    let answered = answered.iter().fold(standing.clone(), |card, event| {
        after(card, &investigation(), event)
    });
    let unanswered = Event::ConsultUnanswered(ConsultUnanswered {
        consult: id(70),
        why: UnansweredWhy::NoSlot.into(),
    });
    let program = Caller::Platform { actor: id(70) };
    let unanswered = after(standing.clone(), &program, &unanswered);
    let close = Event::CardClosed(CardClosed {
        how: Closing::Answer.into(),
        words: None,
    });
    let closed = after(standing, &engineer(), &close);

    let sentence = "No consult stands on the card, and a hand-over answers nothing else: none was asked, or the last is settled already.";
    let nothing_to_answer = Err((
        Code::AlreadySettled,
        Some(NO_CONSULT_STANDS.to_owned()),
        sentence.to_owned(),
    ));
    for card in [&never_asked, &answered, &unanswered, &closed] {
        for command in [handover(91, ANSWER), handover(90, " ")] {
            assert_eq!(met(card, &command, &given), nothing_to_answer);
        }
    }
    let again = met(&consulted(answered, 71), &handover(91, ANSWER), &given).unwrap();
    assert_eq!(
        again.last(),
        Some(&Event::HandoverGiven(HandoverGiven {
            consult: id(71),
            comment: id(91),
        }))
    );
}

/// A hand-over makes a comment, so it is held to what a comment is: an id that no comment of the card has, nor, where it is held, an ask of it; and words.
///
/// Scenario: on the marked bug, which has the comment 30 and the ask 50, a build asked a consult. An investigation's turn hands over by the comment 30; by the comment 50, where it may read private data; and by the comment 90, with two spaces for its words.
///
/// Expected behavior:
/// - the first and the second are refused `duplicate`, each in the sentence that a comment of that id meets;
/// - the last is refused `empty_words`, in a sentence that says that the answer is empty.
#[test]
fn a_hand_over_takes_a_new_comments_id_and_words() {
    let card = consulted(marked(), 70);
    let internal = reading(Classification::Internal);

    let taken = met(&card, &handover(30, ANSWER), &internal);
    let asked = reading(Classification::Restricted);
    let asked = met(&card, &handover(50, ANSWER), &asked);
    let wordless = met(&card, &handover(90, "  "), &internal);

    let refused = |code, sentence: &str| Err((code, None, sentence.to_owned()));
    assert_eq!(
        [taken, asked, wordless],
        [
            refused(
                Code::Duplicate,
                "The card has a comment of this id already."
            ),
            refused(
                Code::Duplicate,
                "The card has an ask of this id already, and a held comment waits as an ask of its own id: give the comment another."
            ),
            refused(Code::EmptyWords, "The answer is empty: give it words."),
        ]
    );
}
