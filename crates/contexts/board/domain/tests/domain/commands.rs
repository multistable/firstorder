// SPDX-License-Identifier: Apache-2.0
//! What a command writes, or why it is refused: the acts that a move means, closing, the guards of a turn, ids already on the card, and a declared tag's group and cap.

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Decision, Declared, Given, Route, Setter, TagType, closing_role, decide,
};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    CardAccepted, CardCreated, CardMoved, Close, Closing, Command, Comment, Create, Event, Grounds,
    Holder, Link, LinkKind, Move, Priority, Reopen, Role, Tag, TagAdded, Target, Untag,
};
use wire::{Code, Open};

use crate::fixtures::{
    ada, apply, bug, card_id, create_bug, engineer, given, id, in_role, now, person, reporter, turn,
};

/// Returns the code of the refusal that `command` by `caller` meets on the bug in `role`, with the facts `given`.
fn refused(command: &Command, caller: &Caller, role: Role, given: &Given) -> Code {
    let card = in_role(&bug().0, role);
    let refusal = decide(Some(&card), command, caller, given, now()).unwrap_err();
    assert!(!refusal.to_string().is_empty(), "{command:?}");
    refusal.code()
}

/// Returns a comment of id `n`.
fn comment(n: u128) -> Command {
    Command::Comment(Comment {
        comment: id(n),
        body: "It drops the last line of every file.".to_owned(),
        to: None,
        private: None,
        reply_to: None,
    })
}

/// Returns a declared tag with no effect but those given.
fn declared() -> Declared {
    Declared {
        group: None,
        setters: Vec::new(),
        route: None,
        card_type: None,
        acceptance: None,
        requires: Vec::new(),
    }
}

/// Creating a card writes it in intake, its tags after it, and its acceptance where a tag lets its creator accept.
///
/// Scenario: an extension creates a card with the tag `form`, which the extension may set, gives the type `question`, is routed with a cap of 3, and lets the extension accept by creating; 2 cards came by it today.
///
/// Expected behavior:
/// - it writes `card.created` in intake with the type `question`, the number 7, no priority said, the program as holder, the extension as reporter and the present engineer by the round robin; then `tag.added` of `form`, declared; then `card.accepted` with no brief and no citation, all about the new card.
#[test]
fn creating_a_card_writes_it_its_tags_and_a_creators_acceptance() {
    let extension = id(60);
    let mut given = given();
    let form = Declared {
        setters: vec![Setter::Actor(extension)],
        route: Some(Route {
            lead: ada(),
            cap_per_day: NonZeroU32::new(3),
        }),
        card_type: Some(TagType {
            is: "question".parse().unwrap(),
            gated: None,
        }),
        acceptance: Some(Acceptance::Creator(vec![extension])),
        ..declared()
    };
    given.tags.insert("form".parse().unwrap(), form);
    given.today.insert("form".parse().unwrap(), 2);
    let create = Command::Create(Create {
        id: card_id(),
        title: "Can the export keep the last line?".to_owned(),
        body: None,
        r#type: None,
        priority: None,
        tags: vec!["form".parse().unwrap()],
        board: None,
        from: None,
        take: None,
    });

    let written = decide(
        None,
        &create,
        &Caller::Extension { actor: extension },
        &given,
        now(),
    )
    .unwrap();

    let events: Vec<Event> = written.iter().map(|line| line.event.clone()).collect();
    assert!(written.iter().all(|line| line.card == card_id()));
    assert_eq!(
        events,
        [
            Event::CardCreated(CardCreated {
                id: card_id(),
                board: "fo".parse().unwrap(),
                number: NonZeroU32::new(7).unwrap(),
                title: "Can the export keep the last line?".to_owned(),
                body: String::new(),
                r#type: Some("question".parse().unwrap()),
                priority: Priority::try_from(0).unwrap(),
                reporter: extension,
                engineer: Some(ada()),
                holder: Open::Known(Holder::Program),
                role: Open::Known(Role::Intake),
                from: None,
            }),
            Event::TagAdded(TagAdded {
                name: "form".parse().unwrap(),
                plain: false,
            }),
            Event::CardAccepted(CardAccepted {
                brief_revision: None,
                cites: None,
            }),
        ]
    );
}

/// A declared tag's cap and group refuse a card that would pass them.
///
/// Scenario: the tag `form` has a cap of 3 and 3 cards came by it today, and a card is created with it; the tags `p1` and `p2` are of one group, and a card carrying `p1` is tagged `p2` by an engineer.
///
/// Expected behavior:
/// - the create is refused `over_cap`;
/// - the tag is refused `tag_conflict`.
#[test]
fn a_tags_cap_and_its_group_refuse_what_would_pass_them() {
    let mut given = given();
    let capped = Declared {
        route: Some(Route {
            lead: ada(),
            cap_per_day: NonZeroU32::new(3),
        }),
        ..declared()
    };
    let grouped = Declared {
        group: Some("priority".parse().unwrap()),
        ..declared()
    };
    given.tags.insert("form".parse().unwrap(), capped);
    given.tags.insert("p1".parse().unwrap(), grouped.clone());
    given.tags.insert("p2".parse().unwrap(), grouped);
    given.today.insert("form".parse().unwrap(), 3);
    let create = Command::Create(Create {
        id: card_id(),
        title: "A card".to_owned(),
        body: None,
        r#type: None,
        priority: None,
        tags: vec!["form".parse().unwrap()],
        board: None,
        from: None,
        take: None,
    });
    let mut card = bug().0;
    card.tags.insert(
        "p1".parse().unwrap(),
        TagAdded {
            name: "p1".parse().unwrap(),
            plain: false,
        },
    );
    let tag = Command::Tag(Tag {
        name: "p2".parse().unwrap(),
    });

    let over = decide(None, &create, &engineer(), &given, now()).unwrap_err();
    let conflict = decide(Some(&card), &tag, &engineer(), &given, now()).unwrap_err();

    assert_eq!(over.code(), Code::OverCap);
    assert_eq!(conflict.code(), Code::TagConflict);
}

/// A drag writes only `card.moved`, and is judged as the act that it means: a drag into done closes the card by its role, a drag into waiting to start accepts it, and a laptop never accepts or declines.
///
/// Scenario: an engineer drags the bug from working into done; the reporter drags it from working into done; an engineer's laptop drags it from intake into waiting to start, and into dropped; the engineer drags it from intake into waiting to start while it carries a tag that says that no one accepts it.
///
/// Expected behavior:
/// - the engineer's drag writes `card.moved` from working into done on their own grounds, and nothing else, and the card is then closed, with no `how`;
/// - the reporter is refused `not_yours`;
/// - the laptop is refused `person_only` both times;
/// - the engineer's drag of the card that no one accepts is refused `not_yours`.
#[test]
fn a_drag_writes_only_its_move_and_is_judged_as_its_act() {
    let working = in_role(&bug().0, Role::Working);
    let to = |role| {
        Command::Move(Move {
            to: role,
            cites: None,
        })
    };
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let mut seq = 10;

    let (dragged, entries) = apply(Some(working), &to(Role::Done), &engineer(), now(), &mut seq);

    let events: Vec<Event> = entries.into_iter().map(|line| line.event).collect();
    assert_eq!(
        events,
        [Event::CardMoved(CardMoved {
            from: Open::Known(Role::Working),
            to: Open::Known(Role::Done),
            grounds: Grounds::Own,
        })]
    );
    let closed = dragged.unwrap().closed.unwrap();
    assert_eq!(closed.how, None);
    assert_eq!(
        refused(
            &to(Role::Done),
            &person(reporter(), PersonRole::Reporter),
            Role::Working,
            &given()
        ),
        Code::NotYours
    );
    assert_eq!(
        refused(&to(Role::WaitingToStart), &laptop, Role::Intake, &given()),
        Code::PersonOnly
    );
    assert_eq!(
        refused(&to(Role::Dropped), &laptop, Role::Intake, &given()),
        Code::PersonOnly
    );
    let mut nobody = given();
    let held = Declared {
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    nobody.tags.insert("held".parse().unwrap(), held);
    let mut card = bug().0;
    card.tags.insert(
        "held".parse().unwrap(),
        TagAdded {
            name: "held".parse().unwrap(),
            plain: false,
        },
    );
    let accept = decide(
        Some(&card),
        &to(Role::WaitingToStart),
        &engineer(),
        &nobody,
        now(),
    );
    assert_eq!(accept.unwrap_err().code(), Code::NotYours);
}

/// Closing puts the card in the role that its `how` names, and a close as a duplicate needs the link to the card that it duplicates.
///
/// Scenario: the bug is closed in each of the five ways; then closed as a duplicate with no link.
///
/// Expected behavior:
/// - merged, data and answer leave it done, and duplicate and not planned dropped, each with its `how`;
/// - the close as a duplicate with no link is refused `no_link`.
#[test]
fn closing_puts_the_card_in_the_role_that_its_how_names() {
    let ways = [
        (Closing::Merged, Role::Done),
        (Closing::Data, Role::Done),
        (Closing::Answer, Role::Done),
        (Closing::Duplicate, Role::Dropped),
        (Closing::NotPlanned, Role::Dropped),
    ];
    let close = |how| Command::Close(Close { how, words: None });
    let link = Command::Link(Link {
        link: id(20),
        kind: LinkKind::duplicate(),
        target: Target::Card(id(101)),
    });

    for (how, role) in ways {
        let mut seq = 10;
        let (linked, _) = apply(Some(bug().0), &link, &engineer(), now(), &mut seq);
        let (card, _) = apply(linked, &close(how), &engineer(), now(), &mut seq);
        let card = card.unwrap();

        assert_eq!(closing_role(how), role, "{how:?}");
        assert_eq!(card.role, Open::Known(role), "{how:?}");
        assert_eq!(card.closed.unwrap().how, Some(Open::Known(how)), "{how:?}");
    }
    assert_eq!(
        refused(
            &close(Closing::Duplicate),
            &engineer(),
            Role::Working,
            &given()
        ),
        Code::NoLink
    );
}

/// A turn acts only while its attempt runs and the program holds its card, and a command that names an id already on the card writes nothing.
///
/// Scenario: a build's ended attempt comments on the bug; a live one comments while a person holds it; the engineer comments twice with the same id.
///
/// Expected behavior:
/// - the ended attempt is refused `not_live`, and the live one `taken`;
/// - the second comment is refused `duplicate`.
#[test]
fn a_turn_acts_while_it_runs_and_an_id_on_the_card_is_written_once() {
    let mut held = bug().0;
    held.holder = Open::Known(wire::board::Holder::Person { actor: ada() });
    let mut seq = 10;
    let (commented, _) = apply(Some(bug().0), &comment(30), &engineer(), now(), &mut seq);

    let ended = decide(
        Some(&bug().0),
        &comment(31),
        &turn(Kind::Build, Attempt::Ended),
        &given(),
        now(),
    );
    let taken = decide(
        Some(&held),
        &comment(31),
        &turn(Kind::Build, Attempt::Live),
        &given(),
        now(),
    );
    let again = decide(
        commented.as_ref(),
        &comment(30),
        &engineer(),
        &given(),
        now(),
    );

    assert_eq!(ended.unwrap_err().code(), Code::NotLive);
    assert_eq!(taken.unwrap_err().code(), Code::Taken);
    assert_eq!(again.unwrap_err().code(), Code::Duplicate);
}

/// A command to a card that the log does not hold is refused `no_card`, and a create of a card that it holds `duplicate`.
///
/// Scenario: a comment is sent to no card; the reporter's create is sent again for the bug.
///
/// Expected behavior:
/// - the comment is refused `no_card`;
/// - the create is refused `duplicate`;
/// - the first create wrote one line, `card.created`.
#[test]
fn a_command_to_no_card_and_a_second_create_are_refused() {
    let (card, entries) = bug();
    let create = create_bug();

    let none = decide(None, &comment(30), &engineer(), &given(), now()).unwrap_err();
    let again = decide(Some(&card), &create, &engineer(), &given(), now()).unwrap_err();

    assert_eq!(none.code(), Code::NoCard);
    assert_eq!(again.code(), Code::Duplicate);
    assert_eq!(entries.len(), 1);
}

/// Untagging a tag that the card does not carry is refused `no_tag`, and writes nothing.
///
/// Scenario: an engineer untags `flaky` from the bug, which carries no tag.
///
/// Expected behavior:
/// - the untag is refused `no_tag`.
#[test]
fn untagging_a_tag_that_the_card_does_not_carry_is_refused_no_tag() {
    let untag = Command::Untag(Untag {
        name: "flaky".parse().unwrap(),
    });

    assert_eq!(
        refused(&untag, &engineer(), Role::Intake, &given()),
        Code::NoTag
    );
}

/// A reopen takes a card that was done back to working, and one that was dropped back to intake, where its decision is unset again.
///
/// Scenario: an engineer closes the bug as merged and reopens it; the engineer drags another copy of the bug from intake into dropped, which declines it, and reopens it.
///
/// Expected behavior:
/// - the merged card is working again, and no longer closed;
/// - the dropped card is in intake again, no longer closed, and awaits a decision.
#[test]
fn a_reopen_takes_a_done_card_back_to_working_and_a_dropped_one_back_to_intake() {
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let close = Command::Close(Close {
        how: Closing::Merged,
        words: None,
    });
    let drop = Command::Move(Move {
        to: Role::Dropped,
        cites: None,
    });
    let mut seq = 10;

    let (merged, _) = apply(Some(bug().0), &close, &engineer(), now(), &mut seq);
    let (reworked, _) = apply(merged, &reopen, &engineer(), now(), &mut seq);
    let (dropped, _) = apply(Some(bug().0), &drop, &engineer(), now(), &mut seq);
    let declined = dropped.as_ref().unwrap().decision;
    let (back, _) = apply(dropped, &reopen, &engineer(), now(), &mut seq);

    let reworked = reworked.unwrap();
    let back = back.unwrap();
    assert_eq!(reworked.role, Open::Known(Role::Working));
    assert_eq!(reworked.closed, None);
    assert_eq!(declined, Decision::Declined);
    assert_eq!(back.role, Open::Known(Role::Intake));
    assert_eq!(back.closed, None);
    assert_eq!(back.decision, Decision::Awaited);
}
