// SPDX-License-Identifier: Apache-2.0
//! The default policy: the files that the program carries, read as a person's policy is read.

use std::collections::BTreeMap;

use firstorder_wire::board::{CardType, Role};
use firstorder_wire::object::{BoardSpec, SettingsSpec};
use firstorder_wire::policy::{
    Board, BoardEntry, Boards, Column, Hold, Kinds, Limits, PAUSED, People, Policy, QUARANTINED,
    Repositories, Stops, Tag, Tags, Type, default_board, default_policy,
};

/// Returns the columns that the default policy's board states: Triage to Canceled, one for each role in the roles' order.
fn columns() -> Vec<Column> {
    let names = [
        "Triage",
        "Backlog",
        "Todo",
        "In Progress",
        "Needs Input",
        "Awaiting Sign-off",
        "Releasing",
        "Done",
        "Canceled",
    ];
    names
        .iter()
        .zip(Role::ALL.iter().copied())
        .map(|(name, role)| Column {
            name: (*name).to_owned(),
            role,
        })
        .collect()
}

/// Returns the types of card that the default policy's board states: `change`, gated, and `question`, not.
fn types() -> BTreeMap<CardType, Type> {
    BTreeMap::from([
        ("change".parse().unwrap(), Type { gated: true }),
        ("question".parse().unwrap(), Type { gated: false }),
    ])
}

/// The default policy is three of the policy's own files, and they read.
///
/// Scenario: the default policy's files are listed by name, and read as the policy.
///
/// Expected behavior:
/// - they are `board.toml`, `people.toml` and `tags.toml`, and no other file: no repository, no limit, no setting and nothing of a kind of session;
/// - they read as a policy, with no problem of their reading.
#[test]
fn the_default_policy_is_three_files_of_the_policy_that_read() {
    let files = default_policy();

    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(names, ["board.toml", "people.toml", "tags.toml"]);
    assert!(Policy::read(&files).is_ok(), "{:?}", Policy::read(&files));
}

/// The default policy holds one board of nine columns, each role once, no person, and the tags `paused` and `quarantined`, each of which holds turns and names no setter.
///
/// Scenario: the default policy's files are read as the policy.
///
/// Expected behavior:
/// - one board, `main`, whose entry gives the prefix `FO`, the columns Triage to Canceled, one for each role in the roles' order, the types `change`, gated, and `question`, not, and a reopen window of 14 days, and leaves out a name, whether it is hidden and whether it is open;
/// - no person;
/// - the tags `paused` and `quarantined`, each with its meaning and a hold of turns, no setter and no other effect, and no other tag;
/// - no repository, each limit its default, and no setting and nothing of a kind of session, so that each is the program's own.
#[test]
fn the_default_policy_holds_one_board_no_person_and_paused() {
    let board = BoardEntry {
        id: "main".parse().unwrap(),
        spec: BoardSpec {
            prefix: Some("FO".to_owned().try_into().unwrap()),
            name: None,
            hidden: None,
            open: None,
            columns: Some(columns()),
            types: Some(types()),
            reopen_within_days: Some(14),
        },
    };
    let people = People { person: Vec::new() };
    let paused = Tag {
        means: "Paused by a person: a running turn of the card is stopped, and none begins until the tag is removed.".to_owned(),
        group: None,
        set_by: Vec::new(),
        route: None,
        card_type: None,
        accept: None,
        hold: Some(Hold { what: Stops::Turns }),
        runner: None,
        scope: None,
        require: Vec::new(),
    };
    let quarantined = Tag {
        means: "Quarantined, since something looks wrong with the card's work: its turns are held until an engineer has looked and removed the tag.".to_owned(),
        ..paused.clone()
    };

    let read = Policy::read(&default_policy()).unwrap();

    assert_eq!(
        read,
        Policy {
            boards: Boards { board: vec![board] },
            people,
            tags: Tags {
                tag: BTreeMap::from([
                    (PAUSED.parse().unwrap(), paused),
                    (QUARANTINED.parse().unwrap(), quarantined),
                ]),
            },
            repositories: Repositories::default(),
            limits: Limits::default(),
            settings: SettingsSpec::default(),
            kinds: Kinds::default(),
        }
    );
}

/// The default board, which every board takes what it leaves out from, is the one that the default policy states, so that the program states each of those values once.
///
/// Scenario: the default board is asked for, and the default policy's files are read as the policy.
///
/// Expected behavior:
/// - it is `main`, with the prefix `FO`, shown and open, which its file leaves to it, and with the columns, the types and the reopen window of 14 days that its file states;
/// - the default policy's one board, in force beside it, is the same.
#[test]
fn the_default_board_is_the_default_policys_one() {
    let policy = Policy::read(&default_policy()).unwrap();

    let default = default_board();

    assert_eq!(
        default,
        &Board {
            id: "main".parse().unwrap(),
            prefix: "FO".to_owned().try_into().unwrap(),
            hidden: false,
            open: true,
            columns: columns(),
            types: types(),
            reopen_within_days: 14,
        }
    );
    assert_eq!(policy.boards.in_force(default), vec![default.clone()]);
}
