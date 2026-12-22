// SPDX-License-Identifier: Apache-2.0
//! The folds of words on a card: comments, notes and asks.

use std::collections::BTreeMap;

use firstorder_board_domain::{Ask, Attempt, Card, Comment, Settled, Standing};
use wire::Open;
use wire::access::{Kind, Role as PersonRole};
use wire::board::{
    Addressee, AskAnswered, AskKind, AskOption, AskPut, AskShown, AskWithdrawn, CommentAdded,
    CommentEdited, CommentWithdrawn, Need, NoteAdded, Via,
};
use wire::log::Event;

use super::{card, fold, later, revision};
use crate::fixtures::{ada, at, engineer, id, now, person, reporter, turn};

/// Returns ada's comment 30, a reply to comment 29 for everyone, written at the tests' noon through the page, with `body`, at the revision `revision_of`, as `standing` says.
fn comment(body: &str, revision_of: u32, standing: Standing) -> Comment {
    Comment {
        author: ada(),
        via: Open::Known(Via::Page),
        at: now(),
        reply_to: Some(id(29)),
        to: Open::Known(Addressee::Everyone),
        private: false,
        body: body.to_owned(),
        revision: revision(revision_of),
        standing,
    }
}

/// Returns the card written by hand with ada's comment 30 as `written`.
fn commented(written: Comment) -> Card {
    Card {
        comments: BTreeMap::from([(id(30), written)]),
        ..card()
    }
}

/// Returns the ask 70 that a build's turn put to the reporter, offering yes and no.
fn put() -> AskPut {
    AskPut {
        ask: id(70),
        kind: Open::Known(AskKind::Question),
        to: Open::Known(Addressee::Reporter),
        private: false,
        question: "Does the export keep the header?".to_owned(),
        options: vec![
            AskOption {
                key: "yes".parse().unwrap(),
                text: "Keep it".to_owned(),
            },
            AskOption {
                key: "no".parse().unwrap(),
                text: "Drop it".to_owned(),
            },
        ],
        recommend: Some("yes".parse().unwrap()),
        default: None,
        reversible: true,
        blocking: false,
        need: Open::Known(Need::ProductDecision),
    }
}

/// Returns the card written by hand with the ask 70 as `ask`.
fn asked(ask: Ask) -> Card {
    Card {
        asks: BTreeMap::from([(id(70), ask)]),
        ..card()
    }
}

/// Returns the ask 70 as the build's turn put it, shown at `shown` and settled as `settled`.
fn ask(shown: Option<wire::Time>, settled: Option<Settled>) -> Ask {
    Ask {
        put: put(),
        asker: id(50),
        shown,
        settled,
    }
}

/// `comment.added` puts the comment on the card, by the line's actor, through its door, at its time, at its first revision, standing.
///
/// Scenario: ada's line at the page adds comment 30, which replies to comment 29.
///
/// Expected behavior:
/// - the card holds comment 30: by ada, through the page, at the line's time, replying to 29, with its body, revision 1, standing; at revision 2.
#[test]
fn comment_added_puts_the_comment_on_the_card_by_the_lines_actor() {
    let added = Event::CommentAdded(CommentAdded {
        comment: id(30),
        reply_to: Some(id(29)),
        to: Open::Known(Addressee::Everyone),
        private: false,
        body: "It drops the last line.".to_owned(),
    });

    assert_eq!(
        fold(Some(card()), &engineer(), &added),
        Some(Card {
            revision: revision(2),
            ..commented(Comment {
                at: later(),
                ..comment("It drops the last line.", 1, Standing::Stands)
            })
        })
    );
}

/// `comment.edited` gives the comment its new words and revision, keeping its author and when it was first written.
///
/// Scenario: ada's comment 30 at revision 1 is edited to revision 2.
///
/// Expected behavior:
/// - comment 30 has the new body at revision 2, still by ada and written at noon; the card is at revision 2.
#[test]
fn comment_edited_gives_the_comment_its_new_words() {
    let start = commented(comment("It drops a line.", 1, Standing::Stands));
    let edited = Event::CommentEdited(CommentEdited {
        comment: id(30),
        revision: revision(2),
        body: "It drops the last line.".to_owned(),
    });

    assert_eq!(
        fold(Some(start), &engineer(), &edited),
        Some(Card {
            revision: revision(2),
            ..commented(comment("It drops the last line.", 2, Standing::Stands))
        })
    );
}

/// `comment.withdrawn` marks the comment withdrawn, keeping its words.
///
/// Scenario: ada withdraws comment 30.
///
/// Expected behavior:
/// - comment 30 is withdrawn, with its body as it was; the card is at revision 2.
#[test]
fn comment_withdrawn_marks_the_comment_withdrawn() {
    let start = commented(comment("It drops a line.", 1, Standing::Stands));
    let withdrawn = Event::CommentWithdrawn(CommentWithdrawn { comment: id(30) });

    assert_eq!(
        fold(Some(start), &engineer(), &withdrawn),
        Some(Card {
            revision: revision(2),
            ..commented(comment("It drops a line.", 1, Standing::Withdrawn))
        })
    );
}

/// `note.added` counts a revision and changes nothing else on the card.
///
/// Scenario: a build's turn notes a step that it took.
///
/// Expected behavior:
/// - the card is as it was, at revision 2.
#[test]
fn note_added_counts_a_revision_alone() {
    let noted = Event::NoteAdded(NoteAdded {
        text: "Ran the export on the sample file.".to_owned(),
    });

    assert_eq!(
        fold(Some(card()), &turn(Kind::Build, Attempt::Live), &noted),
        Some(Card {
            revision: revision(2),
            ..card()
        })
    );
}

/// `ask.put` puts the ask on the card, by the line's actor, not yet shown or settled.
///
/// Scenario: a build's turn puts ask 70 to the reporter.
///
/// Expected behavior:
/// - the card holds ask 70 as put, asked by the turn's actor, not shown and open; at revision 2.
#[test]
fn ask_put_puts_the_ask_on_the_card_by_the_lines_actor() {
    assert_eq!(
        fold(
            Some(card()),
            &turn(Kind::Build, Attempt::Live),
            &Event::AskPut(put())
        ),
        Some(Card {
            revision: revision(2),
            ..asked(ask(None, None))
        })
    );
}

/// `ask.shown` records when the ask first reached its addressee, and a later showing keeps that time.
///
/// Scenario: ask 70 is shown at the line's time; an ask shown at noon is shown again.
///
/// Expected behavior:
/// - the first is shown at the line's time;
/// - the second keeps noon;
/// - each card is at revision 2.
#[test]
fn ask_shown_records_when_the_ask_first_reached_its_addressee() {
    let shown = Event::AskShown(AskShown {
        ask: id(70),
        r#where: Open::Known(Via::Slack),
    });
    let platform = wire::access::Caller::Platform { actor: id(70) };

    assert_eq!(
        fold(Some(asked(ask(None, None))), &platform, &shown),
        Some(Card {
            revision: revision(2),
            ..asked(ask(Some(later()), None))
        })
    );
    assert_eq!(
        fold(Some(asked(ask(Some(now()), None))), &platform, &shown),
        Some(Card {
            revision: revision(2),
            ..asked(ask(Some(now()), None))
        })
    );
}

/// `ask.answered` settles the ask with the option chosen.
///
/// Scenario: the reporter answers ask 70 with `no` and words.
///
/// Expected behavior:
/// - ask 70 is settled as answered with `no`; the card is at revision 2.
#[test]
fn ask_answered_settles_the_ask_with_its_option() {
    let start = asked(ask(Some(at("2026-12-19T12:30:00Z")), None));
    let answered = Event::AskAnswered(AskAnswered {
        ask: id(70),
        option: Some("no".parse().unwrap()),
        words: Some("The header goes.".to_owned()),
    });

    assert_eq!(
        fold(
            Some(start),
            &person(reporter(), PersonRole::Reporter),
            &answered
        ),
        Some(Card {
            revision: revision(2),
            ..asked(ask(
                Some(at("2026-12-19T12:30:00Z")),
                Some(Settled::Answered {
                    option: Some("no".parse().unwrap()),
                })
            ))
        })
    );
}

/// `ask.withdrawn` settles the ask as withdrawn.
///
/// Scenario: the build's turn withdraws ask 70.
///
/// Expected behavior:
/// - ask 70 is settled as withdrawn; the card is at revision 2.
#[test]
fn ask_withdrawn_settles_the_ask_as_withdrawn() {
    let withdrawn = Event::AskWithdrawn(AskWithdrawn {
        ask: id(70),
        reason: "The reporter said so in a comment.".to_owned(),
    });

    assert_eq!(
        fold(
            Some(asked(ask(None, None))),
            &turn(Kind::Build, Attempt::Live),
            &withdrawn
        ),
        Some(Card {
            revision: revision(2),
            ..asked(ask(None, Some(Settled::Withdrawn)))
        })
    );
}
