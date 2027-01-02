// SPDX-License-Identifier: Apache-2.0
//! The fold of the log against the store: folding a card's lines as its commands are decided, and replaying them from no card once they are written as JSON and read back, give the same card. What each kind folds into is the folds' tests' to hold.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Card, Given, MayRead, decide, evolve, replay};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use wire::Sample;
use wire::access::{Caller, Classification, Kind, Role as PersonRole};
use wire::board::{
    Accept, Addressee, Answer, Ask, AskKind, AskOption, Assign, Attach, Check, CheckState, Close,
    Closing, Command, Comment, ConfirmShown, Consult, Create, Decline, Edit, EditComment, HandBack,
    Handover, Link, LinkKind, Move, Need, Note, Pass, Pause, Piece, Priority, Proof, Reopen,
    Resume, SetOwner, Split, Subject, Tag, Take, Target, Unlink, Untag, Via, Waive, WithdrawAsk,
    WithdrawComment,
};
use wire::log::Entry;

use crate::fixtures::{
    INTERNAL_ALONE, a_bug, a_file, ada, card_id, engineer, entry, grace, id, now, pausable, person,
    reporter, turn,
};

/// The board's 30 kinds of entry, as the published language writes them.
const KINDS: [&str; 30] = [
    "card.created",
    "card.edited",
    "card.moved",
    "card.accepted",
    "card.declined",
    "card.closed",
    "card.reopened",
    "card.split",
    "card.taken",
    "card.handed_back",
    "card.assigned",
    "card.owner_set",
    "comment.added",
    "comment.edited",
    "comment.withdrawn",
    "note.added",
    "tag.added",
    "tag.removed",
    "link.added",
    "link.removed",
    "file.attached",
    "ask.put",
    "ask.shown",
    "ask.answered",
    "ask.withdrawn",
    "check.set",
    "check.waived",
    "proof.given",
    "consult.asked",
    "handover.given",
];

/// Returns the given facts of the logs: the tests' board, with file 500 in the store, whose policy lets an investigation read private data, so that its words are held.
fn stored() -> Given {
    Given {
        file: Some(a_file()),
        may_read: MayRead {
            investigate: Classification::Restricted,
            ..INTERNAL_ALONE
        },
        ..pausable()
    }
}

/// Returns the callers that send the commands, by their index: the engineer, the reporter, a build's live turn, the platform and an investigation's live turn.
fn callers() -> [Caller; 5] {
    [
        engineer(),
        person(reporter(), PersonRole::Reporter),
        turn(Kind::Build, Attempt::Live),
        Caller::Platform { actor: id(70) },
        turn(Kind::Investigate, Attempt::Live),
    ]
}

/// Returns the create that begins a log, by the engineer or the reporter, of either type or none and of any priority.
fn create() -> impl Strategy<Value = (Command, usize)> {
    let card_type = proptest::sample::select(vec![Some("bug"), Some("question"), None]);
    (card_type, 0_u8..5, 0_usize..2).prop_map(|(card_type, priority, caller)| {
        let create = Command::Create(Create {
            body: Some("Every file loses it.".to_owned()),
            r#type: card_type.map(|name| name.parse().unwrap()),
            priority: Some(Priority::try_from(priority).unwrap()),
            ..a_bug()
        });
        (create, caller)
    })
}

/// Returns the commands of a card's own facts: edit, move, accept, decline, close, reopen, split, take, hand back, assign and set owner.
fn card_commands() -> impl Strategy<Value = Command> {
    let role = proptest::sample::select(firstorder_board_domain::ROLES.to_vec());
    let how = proptest::sample::select(vec![
        Closing::Merged,
        Closing::Data,
        Closing::Answer,
        Closing::Duplicate,
        Closing::NotPlanned,
    ]);
    let first = NonZeroU32::MIN;
    prop_oneof![
        "[a-z]{1,8}".prop_map(|title| Command::Edit(Edit {
            title: Some(title),
            body: None,
            r#type: Some("question".parse().unwrap()),
            priority: None,
        })),
        role.prop_map(|to| Command::Move(Move { to })),
        Just(Command::Accept(Accept {
            brief_revision: first
        })),
        Just(Command::Decline(Decline {
            brief_revision: first,
            reason: "Not ours to fix.".to_owned()
        })),
        how.prop_map(|how| Command::Close(Close { how, words: None })),
        Just(Command::Reopen(Reopen {
            reason: "It came back.".to_owned()
        })),
        (0_u128..8, 1_usize..3).prop_map(|(n, count)| Command::Split(Split {
            pieces: (0..count)
                .map(|offset| Piece {
                    card: id(600 + n + offset as u128),
                    title: format!("Piece {offset}"),
                })
                .collect()
        })),
        Just(Command::Take(Take {})),
        Just(Command::HandBack(HandBack {})),
        proptest::sample::select(vec![ada(), grace()])
            .prop_map(|engineer| Command::Assign(Assign { engineer })),
        proptest::sample::select(vec![ada(), grace(), reporter()])
            .prop_map(|owner| Command::SetOwner(SetOwner { owner })),
    ]
}

/// Returns the commands of words on a card: comment, edit or withdraw a comment, pass a held one on, note, ask, confirm that an ask was shown, answer and withdraw an ask, consult, and hand over.
fn word_commands() -> impl Strategy<Value = Command> {
    let comment = 0_u128..4;
    let ask = 0_u128..3;
    prop_oneof![
        (comment.clone(), proptest::option::of(0_u128..4)).prop_map(|(n, reply)| {
            Command::Comment(Comment {
                comment: id(200 + n),
                body: format!("Note {n}."),
                to: None,
                private: None,
                reply_to: reply.map(|m| id(200 + m)),
            })
        }),
        comment
            .clone()
            .prop_map(|n| Command::EditComment(EditComment {
                comment: id(200 + n),
                body: format!("Note {n}, again."),
            })),
        comment
            .clone()
            .prop_map(|n| Command::WithdrawComment(WithdrawComment {
                comment: id(200 + n)
            })),
        (0_u128..4, comment).prop_map(|(n, held)| Command::Pass(Pass {
            comment: id(210 + n),
            passes: id(200 + held),
            body: format!("Note {held}, passed on."),
            to: None,
            private: None,
        })),
        Just(Command::Note(Note {
            text: "Ran the export on the sample file.".to_owned()
        })),
        ask.clone().prop_map(|n| Command::Ask(Ask {
            ask: id(700 + n),
            kind: AskKind::Question,
            to: Addressee::Everyone,
            private: None,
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
            reversible: None,
            blocking: Some(true),
            need: Need::ProductDecision,
        })),
        ask.clone()
            .prop_map(|n| Command::ConfirmShown(ConfirmShown {
                ask: id(700 + n),
                r#where: Via::Slack,
            })),
        ask.clone().prop_map(|n| Command::Answer(Answer {
            ask: id(700 + n),
            option: Some("no".parse().unwrap()),
            words: None,
        })),
        ask.clone().prop_map(|n| Command::WithdrawAsk(WithdrawAsk {
            ask: id(700 + n),
            reason: "Answered in a comment.".to_owned(),
        })),
        ask.clone().prop_map(|n| Command::Consult(Consult {
            consult: id(800 + n),
            question: "Does any export hold a policy with no end date?".to_owned(),
        })),
        ask.prop_map(|n| Command::Handover(Handover {
            comment: id(220 + n),
            text: format!("Answer {n}."),
        })),
    ]
}

/// Returns the commands that mark a card: tag, untag, pause, resume, link, unlink, attach, check, waive and give a proof.
fn mark_commands() -> impl Strategy<Value = Command> {
    let tag = proptest::sample::select(vec!["flaky", "ui"]);
    let check = proptest::sample::select(vec!["ci", "lint"]);
    let state = proptest::sample::select(vec![
        CheckState::Pending,
        CheckState::Passed,
        CheckState::Failed,
        CheckState::Rejected,
        CheckState::NotNeeded,
    ]);
    prop_oneof![
        proptest::sample::select(Proof::samples()).prop_map(Command::Proof),
        tag.clone().prop_map(|id| Command::Tag(Tag {
            tag: id.parse().unwrap()
        })),
        tag.prop_map(|id| Command::Untag(Untag {
            tag: id.parse().unwrap()
        })),
        Just(Command::Pause(Pause {
            reason: Some("The brief is wrong.".to_owned())
        })),
        Just(Command::Resume(Resume { reason: None })),
        (0_u128..2).prop_map(|n| Command::Link(Link {
            link: id(300 + n),
            kind: LinkKind::duplicate(),
            target: Target::Card(id(400 + n)),
        })),
        (0_u128..2).prop_map(|n| Command::Unlink(Unlink {
            link: id(300 + n),
            reason: "Not a duplicate after all.".to_owned(),
        })),
        Just(Command::Attach(Attach { file: id(500) })),
        (check.clone(), state).prop_map(|(name, state)| Command::Check(Check {
            check: name.parse().unwrap(),
            subject: Subject::Card,
            state,
            detail: None,
            url: None,
        })),
        check.prop_map(|name| Command::Waive(Waive {
            check: name.parse().unwrap(),
            subject: Subject::Card,
            reason: "It runs in the nightly job.".to_owned(),
        })),
    ]
}

/// Returns logs: a create, then up to 60 commands of every part of the card, each with its caller's index; the investigation sends one in ten.
fn logs() -> impl Strategy<Value = Vec<(Command, usize)>> {
    let step = (
        prop_oneof![card_commands(), word_commands(), mark_commands()],
        prop_oneof![9 => 0_usize..4, 1 => Just(4_usize)],
    );
    (create(), proptest::collection::vec(step, 0..60)).prop_map(|(first, steps)| {
        let mut log = vec![first];
        log.extend(steps);
        log
    })
}

/// Decides each command of `log` in turn, skipping each that is refused, and folds each line about the card as it is decided, never through JSON; returns the card and its lines.
fn decided(log: &[(Command, usize)]) -> (Option<Card>, Vec<Entry>) {
    let who = callers();
    let given = stored();
    let mut card = None;
    let mut entries = Vec::new();
    for (command, caller) in log {
        let caller = &who[*caller];
        let Ok(written) = decide(card.as_ref(), command, caller, &given, now()) else {
            continue;
        };
        for line in written.into_iter().filter(|line| line.card == card_id()) {
            let line = entry(entries.len() as u64 + 1, caller, now(), &line.event);
            card = evolve(card, &line);
            entries.push(line);
        }
    }
    (card, entries)
}

/// Returns the kind of `line`, as the published language writes it.
fn kind(line: &Entry) -> String {
    let written = serde_json::to_value(line).unwrap();
    written["kind"].as_str().unwrap().to_owned()
}

proptest! {
    /// Folding a card's lines as its commands are decided, and replaying them from no card once they are written as JSON and read back, give the same card, whose revision counts its lines.
    ///
    /// Scenario: a log of a create and up to 60 commands, drawn from every command that writes a line, is sent by the engineer, the reporter, a build's turn, the platform or an investigation's turn, whose words are held; each line about the card that is not refused is folded as it is decided, never through JSON; then every line is written as JSON, read back, and replayed from no card.
    ///
    /// Expected behavior:
    /// - the replayed card equals the card folded as the commands were decided;
    /// - its revision is the number of its lines.
    #[test]
    fn replaying_the_written_log_gives_the_card_that_folding_it_as_decided_gave(log in logs()) {
        let (card, entries) = decided(&log);
        let read: Vec<Entry> = entries
            .iter()
            .map(|line| serde_json::from_value(serde_json::to_value(line).unwrap()).unwrap())
            .collect();

        let replayed = replay(&read).unwrap();

        prop_assert_eq!(&replayed, card.as_ref().unwrap());
        prop_assert_eq!(replayed.revision.get() as usize, entries.len());
    }
}

/// The property's logs write every one of the board's 30 kinds of entry, so that each kind is written to the store, read back and replayed.
///
/// Scenario: 300 logs are drawn by the property's generator with a fixed seed, and decided as the property decides them.
///
/// Expected behavior:
/// - the kinds of the lines that they write about their card are, between them, the board's 30.
#[test]
fn the_propertys_logs_write_every_kind_of_entry() {
    let mut runner = TestRunner::deterministic();
    let mut kinds = BTreeSet::new();

    for _ in 0..300 {
        let log = logs().new_tree(&mut runner).unwrap().current();
        let (_, entries) = decided(&log);
        kinds.extend(entries.iter().map(kind));
    }

    let every: BTreeSet<String> = KINDS.into_iter().map(str::to_owned).collect();
    assert_eq!(kinds, every);
}
