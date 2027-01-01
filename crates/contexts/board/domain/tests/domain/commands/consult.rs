// SPDX-License-Identifier: Apache-2.0
//! A consult: a build's turn puts one question at a time to an investigation of its own card, on a card that is open. Who else is refused it is the command table's, and its columns are `table`'s to hold.

use firstorder_board_domain::{Attempt, Card, Given, MayRead, decide, evolve};
use wire::access::{Caller, Classification, Kind};
use wire::board::{
    Close, Closing, Command, Consult, ConsultAsked, ConsultUnanswered, Reopen, Role, UnansweredWhy,
};
use wire::log::Event;
use wire::{CONSULT_STANDS, Code, Open};

use crate::fixtures::{bug, code_of, engineer, entry, given, id, in_role, now, turn};

/// What the consults of these tests ask.
const QUESTION: &str = "Does any export of this year hold a policy with no end date?";

/// Returns the consult numbered `n`, which asks `question`.
fn consult(n: u128, question: &str) -> Command {
    Command::Consult(Consult {
        consult: id(n),
        question: question.to_owned(),
    })
}

/// Returns what `command`, sent by a build's live turn to `card`, writes; or the code of its refusal, with its sentence.
fn met(card: &Card, command: &Command) -> Result<Vec<Event>, (Code, String)> {
    met_under(card, command, &given())
}

/// Returns what [`met`] does, where the command is judged by `given`.
fn met_under(card: &Card, command: &Command, given: &Given) -> Result<Vec<Event>, (Code, String)> {
    let build = turn(Kind::Build, Attempt::Live);
    decide(Some(card), command, &build, given, now())
        .map(|written| written.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| (code_of(&refusal), refusal.to_string()))
}

/// Returns the finer cause of the refusal that `command`, sent by a build's live turn to `card`, meets, where it gives one.
fn finer_cause(card: &Card, command: &Command) -> Option<String> {
    let build = turn(Kind::Build, Attempt::Live);
    let refusal = decide(Some(card), command, &build, &given(), now()).unwrap_err();
    refusal.reason().map(str::to_owned)
}

/// Returns `card` once `event`, by `caller`, is folded into it.
fn after(card: Card, caller: &Caller, event: &Event) -> Card {
    evolve(Some(card), &entry(30, caller, now(), event)).unwrap()
}

/// Returns what a build's turn that asked the consult numbered `n` wrote.
fn asked(n: u128) -> Event {
    Event::ConsultAsked(ConsultAsked {
        consult: id(n),
        question: QUESTION.to_owned(),
    })
}

/// A build's turn asks its card one question at a time: a second is refused while the first stands, and is taken once the first is settled, though never under the first's id.
///
/// Scenario: a build's turn asks the bug, in working, the consult 70. It then sends the consult 71, and 70 again, while 70 stands; and both once more after the program said that 70 goes unanswered, since its investigation ended.
///
/// Expected behavior:
/// - the first writes one line, `consult.asked`, with its id and its question as it was sent;
/// - while it stands, 71 and 70 alike are refused `duplicate`, for the reason `consult_stands`, in the sentence that names the consult that stands;
/// - once it is settled, 71 is written, and 70 is refused `duplicate` still, since the card has a consult of its id, for no reason beside.
#[test]
fn a_build_asks_its_card_one_question_at_a_time() {
    let build = turn(Kind::Build, Attempt::Live);
    let working = in_role(&bug().0, Role::Working);
    let (first, second) = (consult(70, QUESTION), consult(71, QUESTION));
    let unanswered = Event::ConsultUnanswered(ConsultUnanswered {
        consult: id(70),
        why: Open::Known(UnansweredWhy::TurnEnded),
    });

    let taken = met(&working, &first);
    let standing = after(working, &build, &asked(70));
    let while_it_stands = [met(&standing, &second), met(&standing, &first)];
    let stands = [&second, &first].map(|command| finer_cause(&standing, command));
    let program = Caller::Platform { actor: id(70) };
    let settled = after(standing, &program, &unanswered);
    let once_settled = [met(&settled, &second), met(&settled, &first)];

    let duplicate = |sentence: &str| Err((Code::Duplicate, sentence.to_owned()));
    let another = "The consult `00000000-0000-0000-0000-000000000046` stands on the card, and a card has one at a time: an investigation begins on it once this turn has ended.";
    let known = "The card has a consult of this id already.";
    assert_eq!(taken, Ok(vec![asked(70)]));
    assert_eq!(while_it_stands, [duplicate(another), duplicate(another)]);
    assert_eq!(
        stands,
        [
            Some(CONSULT_STANDS.to_owned()),
            Some(CONSULT_STANDS.to_owned())
        ]
    );
    assert_eq!(once_settled, [Ok(vec![asked(71)]), duplicate(known)]);
    assert_eq!(finer_cause(&settled, &first), None);
}

/// A consult is asked on an open card, in words: on a closed card, on which no investigation begins, and in none, it is refused.
///
/// Scenario: a build's turn sends a consult to the bug once an engineer closed it as answered; the same once they opened it again; and one whose question is two spaces, to the bug in working.
///
/// Expected behavior:
/// - on the closed card it is refused `no_such_move`, saying that no investigation begins on it, and on the card that is open again it is written;
/// - the one with no words is refused `empty_words`.
#[test]
fn a_consult_is_asked_on_an_open_card_in_words() {
    let working = in_role(&bug().0, Role::Working);
    let by_engineer = |card: Card, command: Command| {
        let written = decide(Some(&card), &command, &engineer(), &given(), now()).unwrap();
        written
            .iter()
            .fold(card, |card, line| after(card, &engineer(), &line.event))
    };
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });

    let closed = by_engineer(working.clone(), close);
    let on_closed = met(&closed, &consult(70, QUESTION));
    let on_open = met(&by_engineer(closed, reopen), &consult(70, QUESTION));
    let in_no_words = met(&working, &consult(70, "  "));

    let refused = |code, sentence: &str| Err((code, sentence.to_owned()));
    assert_eq!(
        on_closed,
        refused(
            Code::NoSuchMove,
            "The card is closed, and no investigation begins on a closed card."
        )
    );
    assert_eq!(on_open, Ok(vec![asked(70)]));
    assert_eq!(
        in_no_words,
        refused(Code::EmptyWords, "The question is empty: give it words.")
    );
}

/// A consult is shown to everyone who reads its card, and has no private form: so a build whose words are held is refused one, and is told where to write them.
///
/// Scenario: a build's turn sends a consult to the bug, in working, where the policy lets a build read internal data alone, and the same where it lets one read private data.
///
/// Expected behavior:
/// - the first is written;
/// - the second is refused `bad_request`, in the sentence that says to write it in a comment, which is held.
#[test]
fn a_build_whose_words_are_held_is_refused_a_consult() {
    let working = in_role(&bug().0, Role::Working);
    let reading = |build| Given {
        may_read: MayRead {
            build,
            investigate: Classification::Restricted,
        },
        ..given()
    };

    let [open, held] = [Classification::Internal, Classification::Restricted]
        .map(|data| met_under(&working, &consult(70, QUESTION), &reading(data)));

    assert_eq!(open, Ok(vec![asked(70)]));
    assert_eq!(
        held,
        Err((
            Code::BadRequest,
            "This turn's words are held for the card's engineer, and a question to an investigation has no private form to hold them in: write it in a comment, which is held.".to_owned()
        ))
    );
}
