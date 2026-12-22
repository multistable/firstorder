// SPDX-License-Identifier: Apache-2.0
//! The state of a pull that its card's log is owed, against law 12.

use firstorder_landing_domain::owed;
use wire::landing::{Account, PullFound, PullState};

/// The commit that a first merge made.
const FIRST: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// The commit that another merge made.
const SECOND: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Returns the merged state, with the commit `commit`.
fn merged(commit: &str) -> PullState {
    PullState::Merged {
        commit: commit.parse().unwrap(),
    }
}

/// Returns the pull `multistable/firstorder#1` as found in `state`, offered to merge.
fn found(state: PullState) -> PullFound {
    PullFound {
        pull: "multistable/firstorder#1".parse().unwrap(),
        state,
        draft: false,
        latest: FIRST.parse().unwrap(),
        branch: "reminder".parse().unwrap(),
        fork: false,
        author: Account::Person("ada".parse().unwrap()),
        text: "Card: FO-12".to_owned(),
    }
}

/// Returns `pull` as a draft, which its author has not yet offered to merge.
fn drafted(pull: PullFound) -> PullFound {
    PullFound {
        draft: true,
        ..pull
    }
}

/// A pull owes its state as found only where the log's last line of it holds another, a draft being open and a merge final.
///
/// Scenario: each state that the log's last line may hold, none, open, merged or closed, against a pull found open, a draft, merged with another commit than the line's, and closed without merging.
///
/// Expected behavior:
/// - with no line: open, merged and closed, as found, a draft owing open;
/// - after open: nothing for open, a draft or not; merged; closed;
/// - after merged: nothing, whatever is found, a merge with another commit among it;
/// - after closed: open, a draft or not; merged; nothing for closed.
#[test]
fn a_pull_owes_its_state_only_where_its_last_line_holds_another() {
    let open = found(PullState::Open);
    let draft = drafted(found(PullState::Open));
    let merges = found(merged(SECOND));
    let closed = found(PullState::Closed);
    let cases = [
        (
            None,
            [
                Some(PullState::Open),
                Some(PullState::Open),
                Some(merged(SECOND)),
                Some(PullState::Closed),
            ],
        ),
        (
            Some(PullState::Open),
            [None, None, Some(merged(SECOND)), Some(PullState::Closed)],
        ),
        (Some(merged(FIRST)), [None, None, None, None]),
        (
            Some(PullState::Closed),
            [
                Some(PullState::Open),
                Some(PullState::Open),
                Some(merged(SECOND)),
                None,
            ],
        ),
    ];

    for (last, owes) in cases {
        let answered = [&open, &draft, &merges, &closed].map(|found| owed(last.as_ref(), found));
        assert_eq!(answered, owes, "{last:?}");
    }
}

/// A state once written is owed no more: what a pull owes, once the log's last line of it holds it, owes nothing.
///
/// Scenario: every state that the log's last line may hold, against every pull as found, open or a draft, merged with either commit, or closed; and what each owes, written as the last line, against the same pull.
///
/// Expected behavior:
/// - the same pull owes nothing after the line that it owed.
#[test]
fn a_state_once_written_is_owed_no_more() {
    let states = || {
        [
            PullState::Open,
            merged(FIRST),
            merged(SECOND),
            PullState::Closed,
        ]
    };
    let lasts = states().map(Some).into_iter().chain([None]);

    for last in lasts {
        for state in states() {
            for pull in [found(state.clone()), drafted(found(state.clone()))] {
                let written = owed(last.as_ref(), &pull).or_else(|| last.clone());
                assert_eq!(owed(written.as_ref(), &pull), None, "{last:?} {pull:?}");
            }
        }
    }
}
