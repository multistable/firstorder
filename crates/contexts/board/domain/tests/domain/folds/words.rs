// SPDX-License-Identifier: Apache-2.0
//! The folds of words on a card: comments, notes and asks.

use std::collections::BTreeMap;

use firstorder_board_domain::{Ask, Attempt, Card, Comment, Settled, Settling, Standing, evolve};
use serde_json::{Value, json};
use wire::Open;
use wire::access::{Kind, Role as PersonRole};
use wire::board::{
    Addressee, AskAnswered, AskKind, AskOption, AskPut, AskShown, AskWithdrawn, CommentAdded,
    CommentEdited, CommentWithdrawn, Need, NoteAdded, OptionKey, Seq, Via,
};
use wire::log::{Entry, Event};

use super::{card, fold, later, revision};
use crate::fixtures::{ada, at, engineer, id, now, person, reporter, turn};

/// Returns ada's comment 30, a reply to comment 29 for everyone, written by line 2 at the tests' noon through the page, with `body`, at the revision `revision_of`, as `standing` says.
fn comment(body: &str, revision_of: u32, standing: Standing) -> Comment {
    Comment {
        line: Seq::new(2).unwrap(),
        author: ada(),
        via: Open::Known(Via::Page),
        at: now(),
        reply_to: Some(id(29)),
        to: Open::Known(Addressee::Everyone),
        private: false,
        held_for: None,
        passes: None,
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
        held_for: None,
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
/// - the card holds comment 30: of the line, by ada, through the page, at the line's time, replying to 29, with its body, revision 1, standing; at revision 2.
#[test]
fn comment_added_puts_the_comment_on_the_card_by_the_lines_actor() {
    let added = Event::CommentAdded(CommentAdded {
        comment: id(30),
        reply_to: Some(id(29)),
        to: Open::Known(Addressee::Everyone),
        private: false,
        held_for: None,
        passes: None,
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
        private: false,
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

/// `ask.answered` settles the ask with the option chosen and the words said, by the line's actor, at its time.
///
/// Scenario: the reporter answers ask 70 with `no` and words; with `no` alone; and with words alone.
///
/// Expected behavior:
/// - each time ask 70 is settled as answered, by the reporter, at the line's time, with the option and the words that the line gives and nothing in the place of the one that it leaves out; the card is at revision 2.
#[test]
fn ask_answered_settles_the_ask_with_its_option() {
    for (option, words) in [
        (Some("no"), Some("The header goes.")),
        (Some("no"), None),
        (None, Some("The header goes.")),
    ] {
        let option: Option<OptionKey> = option.map(|key| key.parse().unwrap());
        let words = words.map(str::to_owned);
        let start = asked(ask(Some(at("2026-12-19T12:30:00Z")), None));
        let answered = Event::AskAnswered(AskAnswered {
            ask: id(70),
            option: option.clone(),
            words: words.clone(),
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
                    Some(Settled {
                        by: reporter(),
                        at: later(),
                        how: Settling::Answered { option, words },
                    })
                ))
            })
        );
    }
}

/// `ask.withdrawn` settles the ask as withdrawn, with its reason, by the line's actor, at its time.
///
/// Scenario: the build's turn withdraws ask 70, and says why.
///
/// Expected behavior:
/// - ask 70 is settled as withdrawn, by the turn's actor, at the line's time, for the reason that the line gives; the card is at revision 2.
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
            ..asked(ask(
                None,
                Some(Settled {
                    by: id(50),
                    at: later(),
                    how: Settling::Withdrawn {
                        reason: "The reporter said so in a comment.".to_owned(),
                    },
                })
            ))
        })
    );
}

/// An answer and a withdrawal that a release before wrote tell their words, since their lines held them from the first.
///
/// Scenario: the line of an answer by words, and that of a withdrawal, are read from the JSON that a release before wrote, and each is folded into a card that holds ask 70 open.
///
/// Expected behavior:
/// - the first settles the ask as answered, with its words, by its actor and at its time, and the second as withdrawn, with its reason, by its own.
#[test]
fn an_answer_and_a_withdrawal_that_a_release_before_wrote_tell_their_words() {
    let line = |kind: &str, payload: Value| -> Entry {
        let line = json!({
            "seq": 9,
            "at": "2026-12-01T09:30:00Z",
            "actor": "00000000-0000-0000-0000-000000000003",
            "via": "page",
            "policy": 1,
            "card": card().id,
            "revision": 2,
            "kind": kind,
            "payload": payload,
        });
        serde_json::from_value(line).unwrap()
    };
    let ask_70 = "00000000-0000-0000-0000-000000000046";
    let answered = line(
        "ask.answered",
        json!({"ask": ask_70, "words": "The header goes."}),
    );
    let withdrawn = line(
        "ask.withdrawn",
        json!({"ask": ask_70, "reason": "The schema answers it."}),
    );

    let settled = [answered, withdrawn].map(|line| {
        let card = evolve(Some(asked(ask(None, None))), &line).unwrap();
        card.asks[&id(70)].settled.clone().unwrap()
    });

    let (by, at) = (id(3), at("2026-12-01T09:30:00Z"));
    let answered = Settling::Answered {
        option: None,
        words: Some("The header goes.".to_owned()),
    };
    let withdrawn = Settling::Withdrawn {
        reason: "The schema answers it.".to_owned(),
    };
    assert_eq!(
        settled,
        [answered, withdrawn].map(|how| Settled { by, at, how })
    );
}
