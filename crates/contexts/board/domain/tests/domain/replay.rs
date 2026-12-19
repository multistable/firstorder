// SPDX-License-Identifier: Apache-2.0
//! The fold of the log: replaying a card's lines, as the store writes and reads them, gives the card that deciding them made.

use firstorder_board_domain::{decide, evolve, replay};
use proptest::prelude::*;
use wire::access::{Kind, Role as PersonRole};
use wire::board::{
    Assign, Check, CheckState, Close, Closing, Command, Comment, Edit, Entry, HandBack, Link,
    LinkKind, Move, Reopen, Role, Subject, Tag, Take, Target, Untag, WithdrawComment,
};

use crate::fixtures::{ada, bug, engineer, entry, given, id, now, person, reporter, turn};

/// Every role.
const ROLES: [Role; 9] = firstorder_board_domain::ROLES;

/// Returns a strategy of commands that touch every part of the card: its fields, its role, its holder, its engineer, its comments, tags, links and checks.
fn commands() -> impl Strategy<Value = Command> {
    let role = proptest::sample::select(ROLES.to_vec());
    let tag = proptest::sample::select(vec!["bug", "flaky", "ui"]);
    let how = proptest::sample::select(vec![
        Closing::Merged,
        Closing::Data,
        Closing::Answer,
        Closing::NotPlanned,
    ]);
    let state = proptest::sample::select(vec![
        CheckState::Pending,
        CheckState::Passed,
        CheckState::Failed,
    ]);
    prop_oneof![
        role.prop_map(|to| Command::Move(Move { to, cites: None })),
        (0_u128..4).prop_map(|n| Command::Comment(Comment {
            comment: id(200 + n),
            body: format!("Note {n}."),
            to: None,
            private: None,
            reply_to: None,
        })),
        (0_u128..4).prop_map(|n| Command::WithdrawComment(WithdrawComment {
            comment: id(200 + n)
        })),
        tag.clone().prop_map(|name| Command::Tag(Tag {
            name: name.parse().unwrap()
        })),
        tag.prop_map(|name| Command::Untag(Untag {
            name: name.parse().unwrap()
        })),
        how.prop_map(|how| Command::Close(Close { how, words: None })),
        Just(Command::Reopen(Reopen {
            reason: "It came back.".to_owned()
        })),
        Just(Command::Take(Take {})),
        Just(Command::HandBack(HandBack {})),
        Just(Command::Assign(Assign { engineer: ada() })),
        "[a-z]{1,8}".prop_map(|title| Command::Edit(Edit {
            title: Some(title),
            body: None,
            r#type: None,
            priority: None,
        })),
        (0_u128..2).prop_map(|n| Command::Link(Link {
            link: id(300 + n),
            kind: LinkKind::duplicate(),
            target: Target::Card(id(400 + n)),
        })),
        state.prop_map(|state| Command::Check(Check {
            check: "ci".parse().unwrap(),
            subject: Subject::Card,
            state,
            detail: None,
            url: None,
        })),
    ]
}

/// Returns the callers that send the commands: the engineer, the reporter and a build's live turn.
fn callers() -> impl Strategy<Value = usize> {
    0_usize..3
}

proptest! {
    /// Replaying a card's lines after writing them as JSON and reading them back gives the card that deciding them made, and its revision counts them.
    ///
    /// Scenario: the reporter creates a bug; up to 40 commands drawn from every part of the card are sent by the engineer, the reporter or a build's turn, and each that is not refused is folded as it is decided; then every line is written as JSON, read back, and replayed from no card.
    ///
    /// Expected behavior:
    /// - the replayed card equals the card folded as the commands were decided;
    /// - its revision is the number of its lines.
    #[test]
    fn replaying_the_written_log_gives_the_card_that_deciding_made(
        steps in proptest::collection::vec((commands(), callers()), 0..40)
    ) {
        let (card, mut entries) = bug();
        let mut card = Some(card);
        let who = [engineer(), person(reporter(), PersonRole::Reporter), turn(Kind::Build, firstorder_board_domain::Attempt::Live)];
        for (command, caller) in steps {
            let caller = &who[caller];
            let Ok(written) = decide(card.as_ref(), &command, caller, &given(), now()) else {
                continue;
            };
            for line in written {
                let line = entry(entries.len() as u64 + 1, caller, now(), &line.event);
                card = evolve(card, &line);
                entries.push(line);
            }
        }
        let read: Vec<Entry> = entries
            .iter()
            .map(|line| serde_json::from_value(serde_json::to_value(line).unwrap()).unwrap())
            .collect();

        let replayed = replay(&read).unwrap();

        prop_assert_eq!(&replayed, card.as_ref().unwrap());
        prop_assert_eq!(replayed.revision.get() as usize, entries.len());
    }
}
