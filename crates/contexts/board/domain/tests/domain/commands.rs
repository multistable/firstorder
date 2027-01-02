// SPDX-License-Identifier: Apache-2.0
//! What a command writes, or why it is refused: creating, closing, the guards of a turn, ids already on the card, a card's owner, its comments, its consults, the hand-overs that answer them, its proof, and a declared tag's group, cap and setters.

#[cfg(test)]
mod consult;
#[cfg(test)]
mod guards;
#[cfg(test)]
mod handover;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod owner;
#[cfg(test)]
mod pausing;
mod proof;
#[cfg(test)]
mod words;

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Card, Decision, Declared, Route, Setter, TagType, closing_role, decide,
};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    CardAccepted, CardClosed, CardCreated, Close, Closing, Command, Comment, Create, Holder, Link,
    LinkKind, Move, Priority, Reopen, Role, Tag, TagAdded, Target, Untag,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::fixtures::{
    a_bug, ada, apply, bug, card_id, code_of, create_bug, declared, engineer, given, id, in_role,
    now, person, refused, reporter, steward, turn,
};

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

/// Creating a card writes it in intake, its tags after it, and its acceptance where a tag lets its creator accept.
///
/// Scenario: an extension creates a card with the tag `form`, which the extension may set, gives the type `question`, is routed with a cap of 3, and lets the extension accept by creating; 2 cards came by it today.
///
/// Expected behavior:
/// - it writes `card.created` in intake with the type `question`, the number 7, no priority said, the program as holder, the extension as reporter, through `direct`, whose owner owns it, and the present engineer by the round robin; then `tag.added` of `form`, declared; then `card.accepted` with no brief and no citation, all about the new card.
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
        title: "Can the export keep the last line?".to_owned(),
        r#type: None,
        tags: vec!["form".parse().unwrap()],
        ..a_bug()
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
                channel: Some("direct".parse().unwrap()),
                owner: Some(steward()),
            }),
            Event::TagAdded(TagAdded {
                tag: "form".parse().unwrap(),
                plain: false,
                reason: None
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
        title: "A card".to_owned(),
        r#type: None,
        tags: vec!["form".parse().unwrap()],
        ..a_bug()
    });
    let mut card = bug().0;
    card.tags.insert(
        "p1".parse().unwrap(),
        TagAdded {
            tag: "p1".parse().unwrap(),
            plain: false,
            reason: None,
        },
    );
    let tag = Command::Tag(Tag {
        tag: "p2".parse().unwrap(),
    });

    let over = decide(None, &create, &engineer(), &given, now()).unwrap_err();
    let conflict = decide(Some(&card), &tag, &engineer(), &given, now()).unwrap_err();

    assert_eq!(over.code(), Code::OverCap);
    assert_eq!(conflict.code(), Code::TagConflict);
}

/// A declared tag carries an effect, so an engineer adds or removes it themself, or one of its setters does, and never a laptop's session, whoever its person is; a plain tag stays anyone's who marks cards.
///
/// Scenario: the tag `urgent` is declared, its setters the turns of a build and the person 8, who is no engineer; the engineer ada is no setter. On the bug, ada tags it `urgent`; ada's laptop tags it `urgent`; the person 8 tags it `urgent`, and so does their laptop; a build's turn tags it `urgent`; an investigation's turn tags it `urgent`; the reporter, who is neither an engineer nor a setter, tags it `urgent`. Ada's laptop tags it with the plain `later`, and untags `urgent` from the bug that carries it.
///
/// Expected behavior:
/// - ada's tag, the person 8's and the build's are written as `tag.added` of `urgent`, declared;
/// - ada's laptop and the person 8's are refused `person_only`, and so is ada's laptop's untag;
/// - the investigation's turn and the reporter are refused `not_yours`;
/// - the laptop's plain tag is written as `tag.added` of `later`, plain.
#[test]
fn a_declared_tag_is_an_engineers_or_its_setters_and_never_a_laptops() {
    let mut given = given();
    let urgent = Declared {
        setters: vec![Setter::Kind(Kind::Build), Setter::Actor(id(8))],
        ..declared()
    };
    given.tags.insert("urgent".parse().unwrap(), urgent);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let setter = person(id(8), PersonRole::Reporter);
    let setters_laptop = Caller::Laptop {
        actor: id(8),
        role: PersonRole::Reporter,
    };
    let tag = |id: &str| {
        Command::Tag(Tag {
            tag: id.parse().unwrap(),
        })
    };
    let added = |id: &str, plain| {
        Ok(vec![Event::TagAdded(TagAdded {
            tag: id.parse().unwrap(),
            plain,
            reason: None,
        })])
    };
    let card = bug().0;
    let mut tagged = card.clone();
    tagged.tags.insert(
        "urgent".parse().unwrap(),
        TagAdded {
            tag: "urgent".parse().unwrap(),
            plain: false,
            reason: None,
        },
    );
    let untag = Command::Untag(Untag {
        tag: "urgent".parse().unwrap(),
    });
    let met = |card, command: &Command, caller: &Caller| {
        decide(Some(card), command, caller, &given, now())
            .map(|lines| lines.into_iter().map(|line| line.event).collect::<Vec<_>>())
            .map_err(|refusal| code_of(&refusal))
    };

    let by_each = [
        met(&card, &tag("urgent"), &engineer()),
        met(&card, &tag("urgent"), &laptop),
        met(&card, &tag("urgent"), &setter),
        met(&card, &tag("urgent"), &setters_laptop),
        met(&card, &tag("urgent"), &turn(Kind::Build, Attempt::Live)),
        met(
            &card,
            &tag("urgent"),
            &turn(Kind::Investigate, Attempt::Live),
        ),
        met(
            &card,
            &tag("urgent"),
            &person(reporter(), PersonRole::Reporter),
        ),
        met(&card, &tag("later"), &laptop),
        met(&tagged, &untag, &laptop),
    ];

    assert_eq!(
        by_each,
        [
            added("urgent", false),
            Err(Code::PersonOnly),
            added("urgent", false),
            Err(Code::PersonOnly),
            added("urgent", false),
            Err(Code::NotYours),
            Err(Code::NotYours),
            added("later", true),
            Err(Code::PersonOnly),
        ]
    );
}

/// Closing puts the card in the role that its `how` names, and a close as a duplicate needs the link to the card that it duplicates.
///
/// Scenario: the bug in working, linked to the card that it duplicates, is closed in each of the five ways; then the bug in working with no link is closed as a duplicate.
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
        let working = in_role(&bug().0, Role::Working);
        let (linked, _) = apply(Some(working), &link, &engineer(), now(), &mut seq);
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

/// A card in a role that waits for a yes is not closed as not planned, whatever was decided: its no is an engineer's decline or drag, or its reporter's or its owner's withdrawal, and the refusal says so. Once it is out of those roles, it is.
///
/// Scenario: an engineer closes the bug as not planned in intake, in waiting for a yes, in intake once it is accepted and in intake once it is declined; then in working.
///
/// Expected behavior:
/// - in each role that waits for a yes, whatever was decided, the close is refused `before_acceptance`, with a sentence that is true of each card and names `decline` and the withdrawal by the reporter or the owner;
/// - in working, it writes `card.closed` as not planned, with no words.
#[test]
fn a_card_that_waits_for_a_yes_is_not_closed_as_not_planned() {
    let close = Command::Close(Close {
        how: Closing::NotPlanned,
        words: None,
    });
    let refusal = |role, decision| {
        let card = Card {
            decision,
            ..in_role(&bug().0, role)
        };
        let refused = decide(Some(&card), &close, &engineer(), &given(), now()).unwrap_err();
        (code_of(&refused), refused.to_string())
    };
    let sentence = (
        Code::BeforeAcceptance,
        "A card in a role that waits for a yes is not closed as not planned: its no is an engineer's `decline`, with a reason, or their move into dropped, and its reporter or its owner withdraws it by a move into dropped."
            .to_owned(),
    );

    let accepted = Decision::Accepted {
        brief_revision: None,
    };
    let refused = [
        refusal(Role::Intake, Decision::Awaited),
        refusal(Role::WaitingForYes, Decision::Awaited),
        refusal(Role::Intake, accepted),
        refusal(Role::Intake, Decision::Declined),
    ];
    let closed = decide(
        Some(&in_role(&bug().0, Role::Working)),
        &close,
        &engineer(),
        &given(),
        now(),
    )
    .unwrap();

    assert_eq!(
        refused,
        [
            sentence.clone(),
            sentence.clone(),
            sentence.clone(),
            sentence
        ]
    );
    assert_eq!(
        closed
            .into_iter()
            .map(|line| line.event)
            .collect::<Vec<_>>(),
        [Event::CardClosed(CardClosed {
            how: Open::Known(Closing::NotPlanned),
            words: None,
        })]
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
        tag: "flaky".parse().unwrap(),
    });

    assert_eq!(
        refused(&untag, &engineer(), Role::Intake, &given()),
        Code::NoTag
    );
}

/// A reopen takes a card that was done back to working, and one that was dropped back to intake, and unsets nothing: the card carries what was decided.
///
/// Scenario: an engineer closes the bug in working as merged and reopens it; the engineer drags another copy of the bug from intake into dropped, which declines it, and reopens it.
///
/// Expected behavior:
/// - the merged card is working again, and no longer closed;
/// - the dropped card is in intake again, no longer closed, and still declined.
#[test]
fn a_reopen_takes_a_done_card_back_to_working_and_a_dropped_one_back_to_intake() {
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let close = Command::Close(Close {
        how: Closing::Merged,
        words: None,
    });
    let drop = Command::Move(Move { to: Role::Dropped });
    let mut seq = 10;

    let working = in_role(&bug().0, Role::Working);
    let (merged, _) = apply(Some(working), &close, &engineer(), now(), &mut seq);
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
    assert_eq!(back.decision, Decision::Declined);
}
