// SPDX-License-Identifier: Apache-2.0
//! The default policy: the files that the program carries, read as a person's policy is read.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_wire::board::Role;
use firstorder_wire::policy::{
    Board, Boards, Column, Hold, Limits, PAUSED, People, Policy, QUARANTINED, Reminders,
    Repositories, Stops, Tag, Tags, Type, Weekday, Working, default_policy,
};

/// The default policy is three of the policy's own files, and they read.
///
/// Scenario: the default policy's files are listed by name, and read as the policy.
///
/// Expected behavior:
/// - they are `board.toml`, `people.toml` and `tags.toml`, and no other file: no repository and no class;
/// - they read as a policy, with no problem of their reading.
#[test]
fn the_default_policy_is_three_files_of_the_policy_that_read() {
    let files = default_policy();

    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(names, ["board.toml", "people.toml", "tags.toml"]);
    assert!(Policy::read(&files).is_ok(), "{:?}", Policy::read(&files));
}

/// The default policy holds one board of nine columns, each role once, no person, a week of Monday to Friday in UTC, and the tags `paused` and `quarantined`, each of which holds turns and only an engineer sets.
///
/// Scenario: the default policy's files are read as the policy.
///
/// Expected behavior:
/// - one board, `main`, with the prefix `FO`, shown, whose columns are Triage to Canceled, one for each role in the roles' order; whose types are `change`, gated, and `question`, not; and whose reopen window is 14 days;
/// - no person; the days Monday to Friday, the zone `UTC`, and a reminder after 24 hours that no one touched a session;
/// - the tags `paused` and `quarantined`, each with its meaning and a hold of turns, no setter and no other effect, and no other tag;
/// - no repository, and each limit its default.
#[test]
fn the_default_policy_holds_one_board_no_person_and_paused() {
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
    let columns = names
        .iter()
        .zip(Role::ALL.iter().copied())
        .map(|(name, role)| Column {
            name: (*name).to_owned(),
            role,
        })
        .collect();
    let board = Board {
        id: "main".parse().unwrap(),
        prefix: "FO".to_owned().try_into().unwrap(),
        hidden: false,
        columns,
        types: BTreeMap::from([
            ("change".parse().unwrap(), Type { gated: true }),
            ("question".parse().unwrap(), Type { gated: false }),
        ]),
        reopen_within_days: 14,
    };
    let people = People {
        person: Vec::new(),
        working: Working {
            days: vec![
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
            ],
            zone: "UTC".to_owned(),
        },
        reminders: Reminders {
            unseen_after_hours: NonZeroU32::new(24).unwrap(),
        },
    };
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
        }
    );
}
