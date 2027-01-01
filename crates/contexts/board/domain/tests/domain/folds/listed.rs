// SPDX-License-Identifier: Apache-2.0
//! What a list of cards tells of a card, as its lines fold.

use firstorder_board_domain::{Listed, listed, replay};
use wire::Open;
use wire::access::Role as PersonRole;
use wire::board::{
    Assignment, CardAssigned, CardEdited, CardMoved, CardOwnerSet, CardTaken, Grounds, Holder,
    NoteAdded, Role, Seq, TagAdded,
};
use wire::log::{Entry, Event};

use crate::fixtures::{ada, at, bug, engineer, entry, grace, now, person, reporter};

/// Returns the line numbered `seq` that ada writes at `time`.
fn adas(seq: u64, time: &str, event: &Event) -> Entry {
    entry(seq, &engineer(), at(time), event)
}

/// Returns the event of a move from `from` to `to`, on the mover's own grounds.
fn moved(from: Role, to: Role) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(to),
        grounds: Grounds::Own,
    })
}

/// Returns the event that adds the tag `id`.
fn tagged(id: &str) -> Event {
    Event::TagAdded(TagAdded {
        tag: id.parse().unwrap(),
        plain: false,
        reason: None,
    })
}

/// Returns the lines 15 to 22 of the test's scenario, one an hour from 14:00.
fn hourly() -> [Entry; 8] {
    [
        adas(
            15,
            "2026-12-19T14:00:00Z",
            &moved(Role::Intake, Role::Working),
        ),
        adas(16, "2026-12-19T15:00:00Z", &tagged("ui")),
        adas(17, "2026-12-19T16:00:00Z", &tagged("flaky")),
        adas(
            18,
            "2026-12-19T17:00:00Z",
            &Event::CardEdited(CardEdited {
                title: Some("The export drops two lines".to_owned()),
                body: None,
                r#type: None,
                priority: None,
            }),
        ),
        adas(
            19,
            "2026-12-19T18:00:00Z",
            &Event::CardAssigned(CardAssigned {
                engineer: grace(),
                how: Open::Known(Assignment::Person),
            }),
        ),
        adas(
            20,
            "2026-12-19T19:00:00Z",
            &Event::CardOwnerSet(CardOwnerSet { owner: ada() }),
        ),
        adas(
            21,
            "2026-12-19T20:00:00Z",
            &Event::CardTaken(CardTaken {
                from: Open::Known(Holder::Program),
            }),
        ),
        adas(
            22,
            "2026-12-19T21:00:00Z",
            &moved(Role::Working, Role::Working),
        ),
    ]
}

/// A list tells of a card the line that created it, since when it stands in the column of its role, and the fields that its lines fold into, its tags in the order of their ids; and a line that leaves the card in its role leaves its time there as it was.
///
/// Scenario: the line 12 creates the reporter's bug at noon, in intake; the line 14 is a note, at 13:00. Then the line 15 moves it into working at 14:00, and a line each hour after, from 15 to 20, tags it `ui`, tags it `flaky`, gives it another title, gives it to grace as its engineer and to ada as its owner; the line 21 has ada take it at 20:00, and the line 22 moves it from working into working at 21:00. What a list tells of it is asked of the first two lines, and of them all, and of none; and the card beside it is held to the fold of the same lines.
///
/// Expected behavior:
/// - of the first two lines: created by the line 12, in intake since noon, held by the program, the reporter's own, with no engineer and no tag;
/// - of them all: created by the line 12 still, in working since 14:00, with the new title, held by ada, who owns it, grace its engineer, its tags `flaky` and `ui`;
/// - of no line, nothing;
/// - the card beside each is the one that a replay of those lines gives.
#[test]
fn a_list_tells_which_line_created_a_card_and_since_when_it_stands_in_its_role() {
    let creation = bug().1.remove(0).event;
    let by_reporter = person(reporter(), PersonRole::Reporter);
    let seen = Event::NoteAdded(NoteAdded {
        text: "Seen.".to_owned(),
        private: false,
    });
    let mut lines = vec![
        entry(12, &by_reporter, now(), &creation),
        adas(14, "2026-12-19T13:00:00Z", &seen),
    ];

    let first = listed(&lines);
    let first_replayed = replay(&lines);
    lines.extend(hourly());
    let last = listed(&lines);
    let last_replayed = replay(&lines);
    let none = listed(&[]);

    let expected = Listed {
        created: Seq::new(12).unwrap(),
        title: "The export drops the last line".to_owned(),
        card_type: Some("bug".parse().unwrap()),
        role: Open::Known(Role::Intake),
        since: at("2026-12-19T12:00:00Z"),
        holder: Open::Known(Holder::Program),
        owner: reporter(),
        reporter: reporter(),
        engineer: None,
        tags: Vec::new(),
    };
    assert_eq!(first, first_replayed.map(|card| (card, expected.clone())));
    let expected = Listed {
        title: "The export drops two lines".to_owned(),
        role: Open::Known(Role::Working),
        since: at("2026-12-19T14:00:00Z"),
        holder: Open::Known(Holder::Person { actor: ada() }),
        owner: ada(),
        engineer: Some(grace()),
        tags: vec!["flaky".parse().unwrap(), "ui".parse().unwrap()],
        ..expected
    };
    assert_eq!(last, last_replayed.map(|card| (card, expected)));
    assert_eq!(none, None);
}
