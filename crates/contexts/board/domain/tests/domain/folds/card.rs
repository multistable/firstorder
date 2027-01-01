// SPDX-License-Identifier: Apache-2.0
//! The folds of a card's own facts: its creation, its edits, its yes or no, its split, its holder, its engineer and its owner.

use firstorder_board_domain::{Card, Decision};
use wire::Open;
use wire::access::Role as PersonRole;
use wire::board::{
    Assignment, CardAccepted, CardAssigned, CardCreated, CardDeclined, CardEdited, CardHandedBack,
    CardOwnerSet, CardSplit, CardTaken, Holder, Piece, Priority, Role,
};
use wire::log::Event;

use super::{card, fold, later, revision};
use crate::fixtures::{ada, card_id, engineer, grace, id, now, person, reporter, stop};

/// `card.created` makes the card from its fields, with the line's actor as its creator, at its first revision, with nothing on it.
///
/// Scenario: an extension's line creates card 7, a bug that the reporter asked for, of priority 2, through the channel `web-form`, with grace as its owner and ada as its engineer, out of another card.
///
/// Expected behavior:
/// - the card is the one written by hand: the fields of the line, the extension as its creator and the reporter as its reporter, revision 1, awaiting a decision, open, with no pieces, tags, links, comments, files, asks or checks.
#[test]
fn card_created_makes_the_card_with_the_lines_actor_as_its_creator() {
    let extension = wire::access::Caller::Extension { actor: id(60) };
    let created = Event::CardCreated(CardCreated {
        id: card_id(),
        board: "fo".parse().unwrap(),
        number: revision(7),
        title: "The export drops the last line".to_owned(),
        body: "Every file loses it.".to_owned(),
        r#type: Some("bug".parse().unwrap()),
        priority: Priority::try_from(2).unwrap(),
        reporter: reporter(),
        engineer: Some(ada()),
        holder: Open::Known(Holder::Program),
        role: Open::Known(Role::Intake),
        from: Some(id(99)),
        channel: Some("web-form".parse().unwrap()),
        owner: Some(grace()),
    });

    let made = fold(None, &extension, &created);

    assert_eq!(
        made,
        Some(Card {
            body: "Every file loses it.".to_owned(),
            priority: Priority::try_from(2).unwrap(),
            creator: id(60),
            channel: "web-form".parse().unwrap(),
            owner: grace(),
            engineer: Some(ada()),
            from: Some(id(99)),
            ..card()
        })
    );
}

/// A `card.created` that names no channel and no owner, as a program wrote it before a card had either, makes a card of `direct`, which its reporter owns.
///
/// Scenario: an extension's line, read from the JSON that an earlier program wrote, creates card 7, a bug that the reporter asked for, and names neither.
///
/// Expected behavior:
/// - the card is the one written by hand: through `direct`, and the reporter's, never the extension's, which created it.
#[test]
fn a_line_with_neither_reads_as_direct_and_its_reporters() {
    let extension = wire::access::Caller::Extension { actor: id(60) };
    let created: Event = serde_json::from_value(serde_json::json!({
        "kind": "card.created",
        "payload": {
            "id": card_id(),
            "board": "fo",
            "number": 7,
            "title": "The export drops the last line",
            "body": "",
            "type": "bug",
            "priority": 0,
            "reporter": reporter(),
            "holder": {"who": "program"},
            "role": "intake"
        }
    }))
    .unwrap();

    let made = fold(None, &extension, &created).unwrap();

    assert_eq!(made.channel.as_str(), "direct");
    assert_eq!(made.owner, reporter());
    assert_eq!(
        made,
        Card {
            creator: id(60),
            ..card()
        }
    );
}

/// `card.edited` sets what it names and leaves the rest, and a line about no card folds into nothing.
///
/// Scenario: an edit names a new title, body, type and priority; another names only a title; an edit is folded where no card exists.
///
/// Expected behavior:
/// - the first card has the four new values, at revision 2;
/// - the second has the new title and keeps its body, type and priority;
/// - the line about no card gives no card.
#[test]
fn card_edited_sets_what_it_names() {
    let every = Event::CardEdited(CardEdited {
        title: Some("The export drops a line".to_owned()),
        body: Some("Only the last.".to_owned()),
        r#type: Some("question".parse().unwrap()),
        priority: Some(Priority::try_from(1).unwrap()),
    });
    let title = Event::CardEdited(CardEdited {
        title: Some("The export drops a line".to_owned()),
        body: None,
        r#type: None,
        priority: None,
    });

    assert_eq!(
        fold(Some(card()), &engineer(), &every),
        Some(Card {
            title: "The export drops a line".to_owned(),
            body: "Only the last.".to_owned(),
            card_type: Some("question".parse().unwrap()),
            priority: Priority::try_from(1).unwrap(),
            revision: revision(2),
            ..card()
        })
    );
    assert_eq!(
        fold(Some(card()), &engineer(), &title),
        Some(Card {
            title: "The export drops a line".to_owned(),
            revision: revision(2),
            ..card()
        })
    );
    assert_eq!(fold(None, &engineer(), &every), None);
}

/// `card.accepted` records the yes, with the brief's revision that it answered.
///
/// Scenario: an acceptance of the brief at revision 2, citing a comment, is folded into a card that awaits a decision.
///
/// Expected behavior:
/// - the card is accepted after the brief at revision 2, at revision 2, and nothing else changes.
#[test]
fn card_accepted_records_the_yes() {
    let accepted = Event::CardAccepted(CardAccepted {
        brief_revision: Some(revision(2)),
        cites: Some(id(30)),
    });

    assert_eq!(
        fold(Some(card()), &engineer(), &accepted),
        Some(Card {
            decision: Decision::Accepted {
                brief_revision: Some(revision(2)),
            },
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.declined` records the no.
///
/// Scenario: a decline with a reason is folded into a card that awaits a decision.
///
/// Expected behavior:
/// - the card is declined, at revision 2, and stays in intake, open.
#[test]
fn card_declined_records_the_no() {
    let declined = Event::CardDeclined(CardDeclined {
        brief_revision: None,
        cites: None,
        reason: "Not ours to fix.".to_owned(),
    });

    assert_eq!(
        fold(Some(card()), &engineer(), &declined),
        Some(Card {
            decision: Decision::Declined,
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.split` adds its pieces to the card's, in their order.
///
/// Scenario: a card split once into one piece is split again into two.
///
/// Expected behavior:
/// - its pieces are the first piece and then the two new ones, in order, at revision 2.
#[test]
fn card_split_adds_its_pieces_in_order() {
    let start = Card {
        pieces: vec![id(101)],
        ..card()
    };
    let split = Event::CardSplit(CardSplit {
        pieces: vec![
            Piece {
                card: id(102),
                title: "Read the export".to_owned(),
            },
            Piece {
                card: id(103),
                title: "Write the export".to_owned(),
            },
        ],
    });

    assert_eq!(
        fold(Some(start), &engineer(), &split),
        Some(Card {
            pieces: vec![id(101), id(102), id(103)],
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.taken` gives the card to the person whose line it is.
///
/// Scenario: grace's line takes a card that the program holds.
///
/// Expected behavior:
/// - grace holds the card, by a take of hers, through the line's door and at its time, at revision 2.
#[test]
fn card_taken_gives_the_card_to_the_lines_person() {
    let grace_herself = person(grace(), PersonRole::Engineer);
    let taken = Event::CardTaken(CardTaken {
        from: Open::Known(Holder::Program),
    });

    assert_eq!(
        fold(Some(card()), &grace_herself, &taken),
        Some(Card {
            holder: Open::Known(Holder::Person { actor: grace() }),
            taken: Some(stop(&grace_herself, later(), None)),
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.handed_back` gives the card back to the program.
///
/// Scenario: a card that ada holds is handed back.
///
/// Expected behavior:
/// - the program holds it, and no take stands on it, at revision 2.
#[test]
fn card_handed_back_gives_the_card_to_the_program() {
    let start = Card {
        holder: Open::Known(Holder::Person { actor: ada() }),
        taken: Some(stop(&engineer(), now(), None)),
        ..card()
    };

    assert_eq!(
        fold(
            Some(start),
            &engineer(),
            &Event::CardHandedBack(CardHandedBack {})
        ),
        Some(Card {
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.assigned` gives the card its engineer, in place of the one that it had.
///
/// Scenario: a card whose engineer is ada is assigned to grace by a person.
///
/// Expected behavior:
/// - grace is its engineer, at revision 2.
#[test]
fn card_assigned_gives_the_card_its_engineer() {
    let start = Card {
        engineer: Some(ada()),
        ..card()
    };
    let assigned = Event::CardAssigned(CardAssigned {
        engineer: grace(),
        how: Open::Known(Assignment::Person),
    });

    assert_eq!(
        fold(Some(start), &engineer(), &assigned),
        Some(Card {
            engineer: Some(grace()),
            revision: revision(2),
            ..card()
        })
    );
}

/// `card.owner_set` gives the card its owner, in place of the one that it had, and changes nothing else of it.
///
/// Scenario: ada's line gives grace the card that its reporter owns.
///
/// Expected behavior:
/// - grace is its owner, at revision 2, and its reporter is who it was.
#[test]
fn card_owner_set_gives_the_card_its_owner() {
    let set = Event::CardOwnerSet(CardOwnerSet { owner: grace() });

    assert_eq!(
        fold(Some(card()), &engineer(), &set),
        Some(Card {
            owner: grace(),
            revision: revision(2),
            ..card()
        })
    );
}
