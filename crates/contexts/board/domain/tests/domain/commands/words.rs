// SPDX-License-Identifier: Apache-2.0
//! What the board's page says of comments beside who may send each: a reply answers a comment on the card, words are never empty, private words are for somebody, an edit changes the words, and a comment withdrawn already is neither edited nor withdrawn again.

use firstorder_board_domain::{Card, decide};
use wire::board::{
    Addressee, Ask, Command, Comment, CommentEdited, CommentWithdrawn, EditComment, WithdrawComment,
};
use wire::log::Event;
use wire::{Code, Sample as _};

use crate::fixtures::{apply, code_of, engineer, given, id, now};
use crate::table::marked;

/// Returns a comment of id 34 with `body`, which replies to comment `reply_to`, where one is given.
fn comment(body: &str, reply_to: Option<u128>) -> Command {
    Command::Comment(Comment {
        comment: id(34),
        body: body.to_owned(),
        to: None,
        private: None,
        reply_to: reply_to.map(id),
    })
}

/// Returns an edit of comment `n` to `body`.
fn edit(n: u128, body: &str) -> Command {
    Command::EditComment(EditComment {
        comment: id(n),
        body: body.to_owned(),
    })
}

/// Returns a withdrawal of comment `n`.
fn withdraw(n: u128) -> Command {
    Command::WithdrawComment(WithdrawComment { comment: id(n) })
}

/// Returns what `command`, sent by the engineer of the tests, writes on `card`; or the code of its refusal.
fn met(card: &Card, command: &Command) -> Result<Vec<Event>, Code> {
    match decide(Some(card), command, &engineer(), &given(), now()) {
        Ok(written) => Ok(written.into_iter().map(|line| line.event).collect()),
        Err(refusal) => Err(code_of(&refusal)),
    }
}

/// A comment that is not on the card is neither answered, edited nor withdrawn, and a reply to one that is on it is written.
///
/// Scenario: the bug of the command table carries the engineer's comment 30 and the reporter's 32, and no comment 99; the engineer replies to 99, edits it and withdraws it, and then replies to 32.
///
/// Expected behavior:
/// - each of the three is refused `no_comment`;
/// - the reply to 32 is written, one line.
#[test]
fn a_comment_that_is_not_on_the_card_is_not_answered_edited_or_withdrawn() {
    let card = marked();

    for command in [
        comment("Which one?", Some(99)),
        edit(99, "Which one?"),
        withdraw(99),
    ] {
        assert_eq!(met(&card, &command), Err(Code::NoComment), "{command:?}");
    }
    let replied = met(&card, &comment("Which one?", Some(32)));
    assert_eq!(replied.map(|events| events.len()), Ok(1));
}

/// A comment's words are never empty, as it is written and as it is written again.
///
/// Scenario: the engineer comments on the bug of the command table with no words, and edits their comment 30 to two spaces.
///
/// Expected behavior:
/// - both are refused `empty_words`.
#[test]
fn a_comment_of_no_words_is_not_written() {
    let card = marked();

    assert_eq!(met(&card, &comment("", None)), Err(Code::EmptyWords));
    assert_eq!(met(&card, &edit(30, "  ")), Err(Code::EmptyWords));
}

/// Private words are for somebody: a comment, or an ask, that is private and for everyone on the card is refused, since every reader of the card would be shown what its writer meant to hide.
///
/// Scenario: the engineer comments on the bug of the command table privately, for everyone by saying so and by naming nobody, and then for the reporter and for the engineer; and puts an ask privately, for everyone, and then for the reporter.
///
/// Expected behavior:
/// - what is for everyone is refused `bad_request`;
/// - what is for the reporter or for the engineer is written, one line.
#[test]
fn private_words_for_everyone_are_not_written() {
    let card = marked();
    let commented = |to| {
        Command::Comment(Comment {
            comment: id(34),
            body: "The vendor's name is in the log.".to_owned(),
            to,
            private: Some(true),
            reply_to: None,
        })
    };
    let asked = |to| {
        Command::Ask(Ask {
            ask: id(41),
            to,
            private: Some(true),
            ..Ask::samples().swap_remove(0)
        })
    };
    let everyone = [
        commented(None),
        commented(Some(Addressee::Everyone)),
        asked(Addressee::Everyone),
    ];
    let somebody = [
        commented(Some(Addressee::Reporter)),
        commented(Some(Addressee::Engineer)),
        asked(Addressee::Reporter),
    ];

    for command in everyone {
        assert_eq!(met(&card, &command), Err(Code::BadRequest), "{command:?}");
    }
    for command in somebody {
        let written = met(&card, &command).map(|events| events.len());
        assert_eq!(written, Ok(1), "{command:?}");
    }
}

/// An edit gives a comment new words at its next revision, and one that gives it the words that it holds already is refused.
///
/// Scenario: the engineer edits their comment 30, `Go ahead with it.`, to the same words, and then to others.
///
/// Expected behavior:
/// - the first is refused `duplicate`;
/// - the second writes `comment.edited` of comment 30, with the new words, at the revision 2.
#[test]
fn an_edit_that_changes_no_word_is_refused() {
    let card = marked();

    let same = met(&card, &edit(30, "Go ahead with it."));
    let other = met(&card, &edit(30, "Go ahead with it, today."));

    assert_eq!(same, Err(Code::Duplicate));
    let edited = Event::CommentEdited(CommentEdited {
        comment: id(30),
        revision: "2".parse().unwrap(),
        body: "Go ahead with it, today.".to_owned(),
    });
    assert_eq!(other, Ok(vec![edited]));
}

/// A comment is withdrawn once, and a withdrawn one is written again by no edit.
///
/// Scenario: the engineer withdraws their comment 30, and then withdraws it again and edits it to other words.
///
/// Expected behavior:
/// - the first writes `comment.withdrawn` of comment 30;
/// - the other two are refused `duplicate`.
#[test]
fn a_withdrawn_comment_is_neither_withdrawn_nor_edited_again() {
    let card = marked();
    let mut seq = 30;

    let first = met(&card, &withdraw(30));
    let (withdrawn, _) = apply(Some(card), &withdraw(30), &engineer(), now(), &mut seq);
    let withdrawn = withdrawn.unwrap();

    let written = Event::CommentWithdrawn(CommentWithdrawn { comment: id(30) });
    assert_eq!(first, Ok(vec![written]));
    for command in [withdraw(30), edit(30, "Go ahead with it, today.")] {
        assert_eq!(
            met(&withdrawn, &command),
            Err(Code::Duplicate),
            "{command:?}"
        );
    }
}
