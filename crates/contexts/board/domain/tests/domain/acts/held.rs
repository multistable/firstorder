// SPDX-License-Identifier: Apache-2.0
//! What becomes of a turn's words while its kind may read private data: what a held comment and a held ask write, how the ask of a held comment is settled, that no turn ends its card before, and what a refusal says; and what a turn whose words are not held writes, to the letter. In `commands`, each command of the board; in `lowered`, each that an investigation sends once the policy lets it read less; in `passed_on`, a held comment that an engineer passes on.

#[cfg(test)]
mod commands;
#[cfg(test)]
mod lowered;
#[cfg(test)]
mod passed_on;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{Attempt, Card, Given, MayRead, Setter, decide, evolve, waits_for};
use serde_json::json;
use wire::access::{Caller, Classification, Kind, Role as PersonRole};
use wire::board::{
    Addressee, Answer, Ask, AskDefault, AskId, AskKind, AskOption, AskPut, AskWithdrawn,
    Assignment, CardAssigned, Close, Closing, Command, Comment, CommentAdded, CommentId,
    CommentWithdrawn, HeldFor, Move, Need, Role, Why, WithdrawAsk, WithdrawComment,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::fixtures::{
    INTERNAL_ALONE, ada, code_of, declared, engineer, entry, given, grace, id, in_role, now,
    person, platform_decided, reporter, turn,
};
use crate::table::{command_for, marked};

/// What the turns of a team may read whose policy lets an investigation read private data.
const PRIVATE_TOO: MayRead = MayRead {
    build: Classification::Internal,
    investigate: Classification::Restricted,
};

/// Returns an investigation's turn on the card of the tests.
fn investigation() -> Caller {
    turn(Kind::Investigate, Attempt::Live)
}

/// Returns the given facts of a team whose turns may read `may_read`, and whose policy declares the tag `found`, which an investigation sets.
fn team(may_read: MayRead) -> Given {
    let mut found = declared();
    found.setters = vec![Setter::Kind(Kind::Investigate)];
    Given {
        may_read,
        tags: BTreeMap::from([("found".parse().unwrap(), found)]),
        ..given()
    }
}

/// Returns the comment `n` for `to`, private or not as `private` says.
fn comment(n: u128, to: Option<Addressee>, private: Option<bool>) -> Command {
    Command::Comment(Comment {
        comment: id(n),
        body: "The customer has no policy.".to_owned(),
        to,
        private,
        reply_to: None,
    })
}

/// Returns the ask `n` of the kind `kind`, for the reporter.
fn ask(n: u128, kind: AskKind) -> Command {
    Command::Ask(asked(n, kind))
}

/// Returns what the command of [`ask`] asks.
fn asked(n: u128, kind: AskKind) -> Ask {
    Ask {
        ask: id(n),
        kind,
        to: Addressee::Reporter,
        private: None,
        question: "Which customer is it?".to_owned(),
        options: Vec::new(),
        recommend: None,
        default: None,
        reversible: None,
        blocking: Some(true),
        need: Need::MissingContext,
    }
}

/// Returns the withdrawal of the ask `n`.
fn withdrawing(n: u128) -> Command {
    Command::WithdrawAsk(WithdrawAsk {
        ask: id(n),
        reason: "Nobody need know.".to_owned(),
    })
}

/// Returns what `caller`'s `command` to `card` writes under `given`; or the code of its refusal.
fn met(
    card: Option<&Card>,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Code> {
    match decide(card, command, caller, given, now()) {
        Ok(written) => Ok(written.into_iter().map(|line| line.event).collect()),
        Err(refusal) => Err(code_of(&refusal)),
    }
}

/// What is refused for its words says where to write them, and is refused only where the card takes it otherwise: a turn whose attempt has ended is told that, and nothing of its words.
///
/// Scenario: an investigation that may read private data creates a card; another whose attempt has ended creates one too; and the first takes away a link that the card does not hold.
///
/// Expected behavior:
/// - the first is refused `bad_request`, in the sentence that this test writes out;
/// - the second is refused `not_live`, and the third `no_link`.
#[test]
fn a_refusal_of_held_words_says_where_to_write_them() {
    let given = team(PRIVATE_TOO);
    let create = command_for("create");

    let refused = decide(None, &create, &investigation(), &given, now()).unwrap_err();
    let ended = turn(Kind::Investigate, Attempt::Ended);
    let mut bare = marked();
    bare.links.clear();

    assert_eq!(code_of(&refused), Code::BadRequest);
    assert_eq!(
        json!(refused)["message"],
        "This turn's words are held for the card's engineer, and a new card has no private form to hold them in: write it in a comment, which is held."
    );
    assert_eq!(met(None, &create, &ended, &given), Err(Code::NotLive));
    let unlink = command_for("unlink");
    assert_eq!(
        met(Some(&bare), &unlink, &investigation(), &given),
        Err(Code::NoLink)
    );
}

/// Returns the line of the held comment 63, which replies to `reply_to`, and that of the ask that waits on it, both meant as `meant` says.
fn held(meant: HeldFor, reply_to: Option<CommentId>) -> [Event; 2] {
    let held_for = Some(meant);
    let words = "The customer has no policy.";
    [
        Event::CommentAdded(CommentAdded {
            comment: id(63),
            reply_to,
            to: Addressee::Engineer.into(),
            private: true,
            held_for: held_for.clone(),
            passes: None,
            body: words.to_owned(),
        }),
        Event::AskPut(AskPut {
            ask: id(63),
            kind: AskKind::Held.into(),
            to: Addressee::Engineer.into(),
            private: true,
            held_for,
            question: words.to_owned(),
            options: Vec::new(),
            recommend: None,
            default: None,
            reversible: false,
            blocking: false,
            need: Need::Governance.into(),
        }),
    ]
}

/// Returns the line that gives a card the engineer `engineer` by the round robin.
fn assigned(engineer: wire::board::ActorId) -> Event {
    Event::CardAssigned(CardAssigned {
        engineer,
        how: Open::Known(Assignment::RoundRobin),
    })
}

/// Returns `card` with `events` folded onto it, each an investigation's.
fn folded(card: Card, events: &[Event]) -> Card {
    let card = events
        .iter()
        .zip(60..)
        .try_fold(card, |card, (event, seq)| {
            evolve(Some(card), &entry(seq, &investigation(), now(), event))
        });
    card.unwrap()
}

/// A held comment is kept private for the card's engineer, with whom it was meant for, and waits for them as an ask that holds its words and takes its id; a card with no engineer is given one, and one that has an engineer keeps them.
///
/// Scenario: an investigation that may read private data comments, for everyone, on a card with no engineer; then privately, for the reporter, in reply to ada's comment 30, on that card once grace is its engineer; and for everyone on the first where nobody is in the round robin. Last, a comment takes the id of an ask that stands on the card.
///
/// Expected behavior:
/// - the first writes the comment, then ada as the card's engineer by the round robin, then the ask, which then waits for ada alone; and the card's comment says whom it was meant for;
/// - the second writes the comment, which replies to ada's still, and the ask, and no engineer;
/// - the third writes the same two, and the ask waits for nobody;
/// - the last is refused `duplicate`.
#[test]
fn a_held_comment_waits_for_the_cards_engineer_as_an_ask_of_its_words() {
    let bare = marked();
    let graces = Card {
        engineer: Some(grace()),
        ..marked()
    };
    let team = team(PRIVATE_TOO);
    let nobodys = Given {
        engineers: Vec::new(),
        ..team.clone()
    };
    let by = investigation();
    let open = comment(63, None, None);
    let mut private = comment(63, Some(Addressee::Reporter), Some(true));
    if let Command::Comment(comment) = &mut private {
        comment.reply_to = Some(id(30));
    }

    let first = met(Some(&bare), &open, &by, &team).unwrap();
    let second = met(Some(&graces), &private, &by, &team).unwrap();
    let third = met(Some(&bare), &open, &by, &nobodys).unwrap();

    let for_everyone = HeldFor {
        to: Addressee::Everyone.into(),
        private: false,
    };
    let [comment_of_all, ask_of_all] = held(for_everyone, None);
    assert_eq!(
        first,
        [comment_of_all.clone(), assigned(ada()), ask_of_all.clone()]
    );
    let for_the_reporter = HeldFor {
        to: Addressee::Reporter.into(),
        private: true,
    };
    assert_eq!(second, held(for_the_reporter, Some(id(30))));
    assert_eq!(third, [comment_of_all, ask_of_all]);
    let waits = |card: &Card| waits_for(card, &card.asks[&id::<AskId>(63)]);
    let (first, third) = (folded(bare.clone(), &first), folded(bare, &third));
    assert_eq!(waits(&first), BTreeSet::from([ada()]));
    assert_eq!(waits(&third), BTreeSet::new());
    let kept = first.comments[&id::<CommentId>(63)].held_for.clone();
    assert_eq!(kept.map(|held| held.to), Some(Addressee::Everyone.into()));
    let taken = comment(50, None, None);
    assert_eq!(met(Some(&graces), &taken, &by, &team), Err(Code::Duplicate));
}

/// A held ask is put to the card's engineer in place of whom it was meant for, private, and as it was asked otherwise; and no other ask waits beside it.
///
/// Scenario: an investigation that may read private data asks the reporter a plain question that holds its card up, on a card with no engineer: a product decision that can be undone, between two options, of which it recommends the second and takes the first where nobody answers within an hour.
///
/// Expected behavior:
/// - it writes ada as the card's engineer, and the ask: of its own kind, private, for the engineer, meant for the reporter and open; and with all else that it was asked with.
#[test]
fn a_held_ask_is_put_to_the_cards_engineer_instead() {
    let options = [("keep", "Keep it."), ("drop", "Drop it.")].map(|(key, text)| AskOption {
        key: key.parse().unwrap(),
        text: text.to_owned(),
    });
    let default = AskDefault {
        option: "keep".parse().unwrap(),
        after_seconds: serde_json::from_value(json!(3600)).unwrap(),
    };
    let asked = Ask {
        options: options.to_vec(),
        recommend: Some("drop".parse().unwrap()),
        default: Some(default.clone()),
        reversible: Some(true),
        need: Need::ProductDecision,
        ..asked(64, AskKind::Question)
    };

    let written = met(
        Some(&marked()),
        &Command::Ask(asked),
        &investigation(),
        &team(PRIVATE_TOO),
    );

    let put = Event::AskPut(AskPut {
        ask: id(64),
        kind: AskKind::Question.into(),
        to: Addressee::Engineer.into(),
        private: true,
        held_for: Some(HeldFor {
            to: Addressee::Reporter.into(),
            private: false,
        }),
        question: "Which customer is it?".to_owned(),
        options: options.to_vec(),
        recommend: Some("drop".parse().unwrap()),
        default: Some(default),
        reversible: true,
        blocking: true,
        need: Need::ProductDecision.into(),
    });
    assert_eq!(written, Ok(vec![assigned(ada()), put]));
}

/// The ask of a held comment is the board's alone to put, and no answer settles it: the engineer withdraws it, and so does the withdrawal of its comment; and whoever it is not for is told that alone.
///
/// Scenario: ada and a build each put an ask of the kind `held`. An investigation's comment is held on a card that is then ada's, and ada and the reporter each answer the ask that waits on it; ada withdraws it; and the investigation withdraws the comment, while the ask waits and once ada withdrew it. On a card beside it ada's question 50 waits, and a comment of the investigation's that is not held has its id, since an ask and a comment may have one; the investigation withdraws that one too.
///
/// Expected behavior:
/// - both asks are refused `bad_request`;
/// - ada's answer is refused `bad_request`, in the sentence that this test writes out, and the reporter's `not_yours`;
/// - ada's withdrawal writes `ask.withdrawn`, with her reason;
/// - the comment's writes `comment.withdrawn`, and the withdrawal of the ask after it, for a reason that holds none of its words; and once the ask is settled, `comment.withdrawn` alone;
/// - so does that of the comment 50, and ada's question waits still.
#[test]
fn no_answer_settles_the_ask_of_a_held_comment_and_a_withdrawal_does() {
    let team = team(PRIVATE_TOO);
    let asks = ask(65, AskKind::Held);
    let by = investigation();
    let written = met(Some(&marked()), &comment(63, None, None), &by, &team).unwrap();
    let card = folded(marked(), &written);
    let answer = Command::Answer(Answer {
        ask: id(63),
        option: None,
        words: Some("Send it.".to_owned()),
    });
    let the_reporter = person(reporter(), PersonRole::Reporter);
    let comments = Command::WithdrawComment(WithdrawComment { comment: id(63) });

    for caller in [engineer(), turn(Kind::Build, Attempt::Live)] {
        assert_eq!(
            met(Some(&card), &asks, &caller, &team),
            Err(Code::BadRequest)
        );
    }
    let answered = [engineer(), the_reporter].map(|by| met(Some(&card), &answer, &by, &team));
    assert_eq!(answered, [Err(Code::BadRequest), Err(Code::NotYours)]);
    let refused = decide(Some(&card), &answer, &engineer(), &team, now()).unwrap_err();
    assert_eq!(
        json!(refused)["message"],
        "The ask holds an agent's words for the card's engineer, and no answer settles it: an engineer passes the words on as themselves, by a comment that names the held one, or the ask is withdrawn, with the reason that they are not passed on."
    );
    let hers = met(Some(&card), &withdrawing(63), &engineer(), &team).unwrap();
    let withdrawn = |reason: &str| {
        Event::AskWithdrawn(AskWithdrawn {
            ask: id(63),
            reason: reason.to_owned(),
        })
    };
    assert_eq!(hers, [withdrawn("Nobody need know.")]);
    let gone = Event::CommentWithdrawn(CommentWithdrawn { comment: id(63) });
    assert_eq!(
        met(Some(&card), &comments, &by, &team),
        Ok(vec![gone.clone(), withdrawn("The comment was withdrawn.")])
    );
    let settled = folded(card, &hers);
    assert_eq!(met(Some(&settled), &comments, &by, &team), Ok(vec![gone]));
    let open = self::team(INTERNAL_ALONE);
    let beside = met(Some(&marked()), &comment(50, None, None), &by, &open).unwrap();
    let beside = folded(marked(), &beside);
    let takes_back = Command::WithdrawComment(WithdrawComment { comment: id(50) });
    let gone = Event::CommentWithdrawn(CommentWithdrawn { comment: id(50) });
    assert_eq!(met(Some(&beside), &takes_back, &by, &team), Ok(vec![gone]));
}

/// No turn moves a card into done while a comment on it is held, since a card whose answer waits for its engineer is not done: it is told where the engineer finds the comment, and moves the card there. Whoever else ends the card is refused nothing for it, and nothing but a comment that still waits keeps a turn from it.
///
/// Scenario: on a question, which waits for no yes and is worked on, an investigation that may read private data comments. It moves the card into done, from working and then from needs a person, and a build does so from working; and the investigation moves it into needs a person. Ada moves the card into done, and closes it as answered, and the platform moves it from landing into done, since all is merged. Last the investigation moves into done the card of which ada withdrew the ask, and one on which a question of its own is held, and no comment.
///
/// Expected behavior:
/// - each of the three is refused `no_such_move`, in the sentence that this test writes out;
/// - every one after them is taken.
#[test]
fn no_turn_ends_a_card_on_which_a_comment_is_held() {
    let team = team(PRIVATE_TOO);
    let (by, build) = (investigation(), turn(Kind::Build, Attempt::Live));
    let by_ada = engineer();
    let question = Card {
        card_type: Some("question".parse().unwrap()),
        ..in_role(&marked(), Role::Working)
    };
    let then = |card: &Card, command: &Command, by: &Caller| {
        folded(card.clone(), &met(Some(card), command, by, &team).unwrap())
    };
    let into = |to| Command::Move(Move { to });
    let held = then(&question, &comment(63, None, None), &by);
    let waiting = in_role(&held, Role::NeedsPerson);

    for (card, by) in [(&held, &by), (&waiting, &by), (&held, &build)] {
        let refused = decide(Some(card), &into(Role::Done), by, &team, now()).unwrap_err();
        assert_eq!(code_of(&refused), Code::NoSuchMove);
        assert_eq!(
            json!(refused)["message"],
            "A comment on the card is held for its engineer, who has still to decide on it, so no agent moves the card into done: move it into needs a person, or leave it there, where its engineer finds the comment."
        );
    }
    let settled = then(&held, &withdrawing(63), &by_ada);
    let asking = then(&question, &ask(64, AskKind::Question), &by);
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });
    for (card, command, by) in [
        (&held, into(Role::NeedsPerson), &by),
        (&held, into(Role::Done), &by_ada),
        (&held, close, &by_ada),
        (&settled, into(Role::Done), &by),
        (&asking, into(Role::Done), &by),
    ] {
        let taken = met(Some(card), &command, by, &team);
        assert!(taken.is_ok(), "{command:?}: {taken:?}");
    }
    let landing = in_role(&held, Role::Landing);
    let merged = platform_decided(&landing, Role::Done, Why::AllMerged);
    assert!(merged.is_ok(), "{merged:?}");
}

/// Where an investigation reads internal data alone, its words are kept as it wrote them, and so is every line of theirs, to the letter: nothing says that any are held, no ask is put beside a comment, and the card is given no engineer.
///
/// Scenario: on a card with no engineer, an investigation whose kind reads internal data alone comments for everyone, puts a question to the reporter, and writes a note.
///
/// Expected behavior:
/// - each writes one line, whose payload is what this test writes out.
#[test]
fn words_that_are_not_held_are_written_to_the_letter_as_they_were() {
    let commands = [
        comment(63, None, None),
        ask(64, AskKind::Question),
        command_for("note"),
    ];

    let written = commands.map(|command| {
        let met = met(
            Some(&marked()),
            &command,
            &investigation(),
            &team(INTERNAL_ALONE),
        );
        let payloads = met.unwrap().into_iter();
        payloads
            .map(|event| json!(event)["payload"].to_string())
            .collect::<Vec<_>>()
    });

    assert_eq!(
        written,
        [
            [
                r#"{"comment":"00000000-0000-0000-0000-00000000003f","to":"everyone","private":false,"body":"The customer has no policy."}"#
            ],
            [
                r#"{"ask":"00000000-0000-0000-0000-000000000040","kind":"question","to":"reporter","private":false,"question":"Which customer is it?","options":[],"reversible":false,"blocking":true,"need":"missing_context"}"#
            ],
            [r#"{"text":"Ran the export on the sample file."}"#],
        ]
    );
}
