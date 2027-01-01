// SPDX-License-Identifier: Apache-2.0
//! The acts that a move means, through `decide`: a drag into done closes, a drag into waiting to start accepts and a drag into dropped declines, each judged as its act; a drop of a card by its reporter or its owner withdraws it; and a tag's word on a card's gate. In `held`, what an agent's words become while they are held.

#[cfg(test)]
mod held;
#[cfg(test)]
mod owners;

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Attempt, Author, Card, Decision, Declared, Gate, TagType, Written, decide, gate,
};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Assignment, CardAssigned, CardClosed, CardDeclined, CardMoved, Close, Closing, Command,
    Comment, Decline, Grounds, Link, LinkKind, Move, Role, TagAdded, Target, Why,
};
use wire::log::{Entry, Event};
use wire::{Code, Open};

use crate::fixtures::{
    ada, apply, bug, code_of, create_bug, decided, declared, engineer, given, id, in_role, now,
    person, platform_decided, refused, reporter, turn,
};

/// Returns a move into `to`, citing nothing.
pub(crate) fn to(to: Role) -> Command {
    Command::Move(Move { to, cites: None })
}

/// Returns the events of `entries`, in order.
fn events(entries: Vec<Entry>) -> Vec<Event> {
    entries.into_iter().map(|line| line.event).collect()
}

/// Returns the events of what a decision writes.
fn written(lines: Vec<Written>) -> Vec<Event> {
    lines.into_iter().map(|line| line.event).collect()
}

/// A drag writes `card.moved`, and `card.assigned` beside it where it gives the card an engineer, but never its act's own event; it is judged as the act that it means: a drag into done closes the card by its role, a drag into waiting to start accepts it, and a laptop never accepts or declines.
///
/// Scenario: an engineer drags the bug from working into done; the engineer drags the bug, which has no engineer, from intake into waiting to start; the reporter drags it from working into done; an engineer's laptop drags it from intake into waiting to start, and into dropped.
///
/// Expected behavior:
/// - the drag into done writes `card.moved` from working into done on their own grounds, and nothing else, and the card is then closed, with no `how`;
/// - the drag into waiting to start writes `card.moved` from intake into waiting to start on their own grounds, then `card.assigned` of the engineer as its mover, and no `card.accepted`; the card is then accepted with no brief, and the engineer is its engineer;
/// - the reporter is refused `not_yours`;
/// - the laptop is refused `person_only` both times.
#[test]
fn a_drag_writes_its_move_and_any_assignment_and_is_judged_as_its_act() {
    let working = in_role(&bug().0, Role::Working);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let mut seq = 10;

    let (done, closing) = apply(Some(working), &to(Role::Done), &engineer(), now(), &mut seq);
    let (accepted, accepting) = apply(
        Some(bug().0),
        &to(Role::WaitingToStart),
        &engineer(),
        now(),
        &mut seq,
    );

    let moved = |from, to| {
        Event::CardMoved(CardMoved {
            from: Open::Known(from),
            to: Open::Known(to),
            grounds: Grounds::Own,
        })
    };
    assert_eq!(events(closing), [moved(Role::Working, Role::Done)]);
    assert_eq!(done.unwrap().closed.unwrap().how, None);
    assert_eq!(
        events(accepting),
        [
            moved(Role::Intake, Role::WaitingToStart),
            Event::CardAssigned(CardAssigned {
                engineer: ada(),
                how: Open::Known(Assignment::Mover),
            }),
        ]
    );
    let accepted = accepted.unwrap();
    assert_eq!(
        (accepted.decision, accepted.engineer),
        (
            Decision::Accepted {
                brief_revision: None
            },
            Some(ada())
        )
    );
    let reporter = person(reporter(), PersonRole::Reporter);
    assert_eq!(
        refused(&to(Role::Done), &reporter, Role::Working, &given()),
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
}

/// A tag that gives a card its type decides whether the card waits for a yes where it says so, and the board's word for the type decides it otherwise; a card of no type, or of one that the board does not know, is untyped.
///
/// Scenario: the board's bugs wait for a yes. A bug carries the tag `quick`, which gives the type bug and says that it waits for none; another bug carries no tag; a card's type is `chore`, which the board does not know; another card has no type. A build's turn then moves the bug tagged `quick` from intake into working.
///
/// Expected behavior:
/// - the tagged bug is ungated, the plain bug gated, and the chore and the card of no type untyped;
/// - the turn's move writes `card.moved`, as the agent's row for ungated cards allows, and `card.assigned` to the present engineer by the round robin, as law 6 gives an ungated card that is begun.
#[test]
fn a_tags_word_on_its_type_decides_a_cards_gate() {
    let mut quick = given();
    let declared_quick = Declared {
        card_type: Some(TagType {
            is: "bug".parse().unwrap(),
            gated: Some(false),
        }),
        ..declared()
    };
    quick.tags.insert("quick".parse().unwrap(), declared_quick);
    let tagged = Card {
        tags: [(
            "quick".parse().unwrap(),
            TagAdded {
                tag: "quick".parse().unwrap(),
                plain: false,
                reason: None,
            },
        )]
        .into(),
        ..bug().0
    };
    let typed = |card_type: Option<&str>| Card {
        card_type: card_type.map(|name| name.parse().unwrap()),
        ..bug().0
    };
    let build = turn(Kind::Build, Attempt::Live);

    let moved = decide(Some(&tagged), &to(Role::Working), &build, &quick, now());

    assert_eq!(
        [
            gate(&tagged, &quick),
            gate(&bug().0, &quick),
            gate(&typed(Some("chore")), &quick),
            gate(&typed(None), &quick),
        ],
        [Gate::Ungated, Gate::Gated, Gate::Untyped, Gate::Untyped]
    );
    assert_eq!(
        written(moved.unwrap()),
        [
            Event::CardMoved(CardMoved {
                from: Open::Known(Role::Intake),
                to: Open::Known(Role::Working),
                grounds: Grounds::Own,
            }),
            Event::CardAssigned(CardAssigned {
                engineer: ada(),
                how: Open::Known(Assignment::RoundRobin),
            })
        ]
    );
}

/// Returns the bug with the reporter's comment 32 and the engineer ada's comment 33.
fn with_words() -> Card {
    let mut seq = 1;
    let mut card = Some(bug().0);
    for (n, author) in [
        (32, person(reporter(), PersonRole::Reporter)),
        (33, engineer()),
    ] {
        let said = Command::Comment(Comment {
            comment: id(n),
            body: "Drop it.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        });
        card = apply(card, &said, &author, now(), &mut seq).0;
    }
    card.unwrap()
}

/// A reporter's move of their card into dropped is their withdrawal, never a no, whoever brings it: their own move, or a turn's that cites their words. It writes `card.moved` alone, and the card folds into no decline. A decline is an engineer's no, and no turn declines a card by citing an engineer's words.
///
/// Scenario: the bug carries the reporter's comment 32 and the engineer's comment 33. The reporter drags it into dropped, and sends `decline`; a build's turn moves it into dropped citing comment 32; an engineer sends `decline`; a build's turn moves it into dropped citing comment 33.
///
/// Expected behavior:
/// - the reporter's drag writes `card.moved` on their own grounds, and the turn's citing the reporter writes `card.moved` on the cited grounds, each alone: the card is dropped and still awaits a decision;
/// - the reporter's `decline` is refused `not_yours`;
/// - the engineer's `decline` writes `card.declined`, and the card is declined;
/// - the turn citing the engineer is refused `not_the_reporter`.
#[test]
fn a_reporters_drop_of_their_own_card_is_a_withdrawal_and_no_decline() {
    let card = with_words();
    let reporters = Author::Person(PersonRole::Reporter);
    let engineers = Author::Person(PersonRole::Engineer);
    let the_reporter = person(reporter(), PersonRole::Reporter);
    let build = turn(Kind::Build, Attempt::Live);
    let decline = Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        cites: None,
        reason: "Not needed any more.".to_owned(),
    });
    let citing = |n| {
        Command::Move(Move {
            to: Role::Dropped,
            cites: Some(id(n)),
        })
    };
    let moved = |grounds| {
        Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Dropped),
            grounds,
        })
    };

    let own = decided(&card, &to(Role::Dropped), &the_reporter, reporters).unwrap();
    let relayed = decided(&card, &citing(32), &build, reporters).unwrap();
    let refused = decided(&card, &decline, &the_reporter, reporters);
    let declined = decided(&card, &decline, &engineer(), engineers).unwrap();
    let cited_no = decided(&card, &citing(33), &build, engineers);

    for ((events, folded), grounds) in [(own, Grounds::Own), (relayed, Grounds::Cited(id(32)))] {
        assert_eq!(events, [moved(grounds)]);
        assert_eq!(
            (folded.known_role(), folded.decision),
            (Some(Role::Dropped), Decision::Awaited)
        );
    }
    assert_eq!(refused.unwrap_err(), Code::NotYours);
    assert_eq!(
        declined.0,
        [Event::CardDeclined(CardDeclined {
            brief_revision: None,
            cites: None,
            reason: "Not needed any more.".to_owned(),
        })]
    );
    assert_eq!(declined.1.decision, Decision::Declined);
    assert_eq!(cited_no.unwrap_err(), Code::NotTheReporter);
}

/// A reporter who is also an engineer says no to their own card two ways: their own move of it into dropped is their withdrawal, and their `decline` is an engineer's no, written as one.
///
/// Scenario: the engineer ada creates a bug, so she is its reporter, and it waits for a yes in intake. She drags it into dropped; on the same card, she sends `decline`.
///
/// Expected behavior:
/// - the drag writes `card.moved` from intake into dropped on her own grounds, alone, and the card is dropped and still awaits a decision;
/// - the `decline` writes `card.declined` at no brief, citing nothing, with her reason, and the card is declined.
#[test]
fn a_reporter_who_is_an_engineer_withdraws_by_a_move_and_declines_by_decline() {
    let mut seq = 0;
    let card = apply(None, &create_bug(), &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let decline = Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        cites: None,
        reason: "Not needed any more.".to_owned(),
    });
    let cited = Author::Person(PersonRole::Engineer);

    let withdrawn = decided(&card, &to(Role::Dropped), &engineer(), cited).unwrap();
    let declined = decided(&card, &decline, &engineer(), cited).unwrap();

    assert_eq!(card.reporter, ada());
    assert_eq!(
        withdrawn.0,
        [Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Dropped),
            grounds: Grounds::Own,
        })]
    );
    assert_eq!(
        (withdrawn.1.known_role(), withdrawn.1.decision),
        (Some(Role::Dropped), Decision::Awaited)
    );
    assert_eq!(
        declined.0,
        [Event::CardDeclined(CardDeclined {
            brief_revision: None,
            cites: None,
            reason: "Not needed any more.".to_owned(),
        })]
    );
    assert_eq!(declined.1.decision, Decision::Declined);
}

/// A laptop's session never accepts, declines or withdraws a card, which its person does, and its refusal names the act: a move into waiting to start or dropped out of a role that waits for a yes accepts or declines, and any move of its person's own card into dropped withdraws it. Its other moves into dropped are written.
///
/// Scenario: an engineer's laptop drags the bug, which the reporter reported, from intake into waiting to start, and into dropped; the reporter's laptop drags it from intake into dropped, and from working into dropped; the engineer's laptop drags it from working into dropped.
///
/// Expected behavior:
/// - the first four are refused `person_only`, each with a sentence that names the move and its act: accepts, declines, withdraws and withdraws;
/// - the last writes `card.moved` from working into dropped on its own grounds.
#[test]
fn a_laptop_never_accepts_declines_or_withdraws() {
    let laptop = |actor, role| Caller::Laptop { actor, role };
    let engineers = laptop(ada(), PersonRole::Engineer);
    let reporters = laptop(reporter(), PersonRole::Reporter);
    let in_intake = bug().0;
    let working = in_role(&in_intake, Role::Working);
    let refusal = |card: &Card, to_role, caller: &Caller| {
        let refused = decide(Some(card), &to(to_role), caller, &given(), now()).unwrap_err();
        (code_of(&refused), refused.to_string())
    };
    let sentence = |from, to, act| {
        (
            Code::PersonOnly,
            format!(
                "A move from {from} into {to} {act} the card, which its person does, never their laptop's session."
            ),
        )
    };

    let refused = [
        refusal(&in_intake, Role::WaitingToStart, &engineers),
        refusal(&in_intake, Role::Dropped, &engineers),
        refusal(&in_intake, Role::Dropped, &reporters),
        refusal(&working, Role::Dropped, &reporters),
    ];
    let engineers_drop = decide(
        Some(&working),
        &to(Role::Dropped),
        &engineers,
        &given(),
        now(),
    )
    .unwrap();

    assert_eq!(
        refused,
        [
            sentence("intake", "waiting to start", "accepts"),
            sentence("intake", "dropped", "declines"),
            sentence("intake", "dropped", "withdraws"),
            sentence("working", "dropped", "withdraws"),
        ]
    );
    assert_eq!(
        written(engineers_drop),
        [Event::CardMoved(CardMoved {
            from: Open::Known(Role::Working),
            to: Open::Known(Role::Dropped),
            grounds: Grounds::Own,
        })]
    );
}

/// The platform's moves follow a decision and make none: its move into waiting to start for `accepted` follows a yes already on the card, and its move into dropped for `declined` an engineer's no; without one, each is refused.
///
/// Scenario: on the bug, which awaits a decision in intake, the platform moves it into waiting to start for `accepted`, and into dropped for `declined`. An engineer accepts the bug, and the platform then moves it into waiting to start for `accepted`; an engineer declines it, and the platform then moves it into dropped for `declined`.
///
/// Expected behavior:
/// - on the bug that awaits a decision, the first is refused `before_acceptance` and the second `no_such_move`;
/// - after the yes, the move writes `card.moved` from intake into waiting to start for `accepted`, and `card.assigned` of ada by the round robin, and the card stays accepted at no brief;
/// - after the no, the move writes `card.moved` from intake into dropped for `declined`, and the card stays declined.
#[test]
fn the_platform_follows_a_yes_or_a_no_and_makes_neither() {
    let first = NonZeroU32::MIN;
    let accept = Command::Accept(Accept {
        brief_revision: first,
        cites: None,
    });
    let decline = Command::Decline(Decline {
        brief_revision: first,
        cites: None,
        reason: "Not needed any more.".to_owned(),
    });
    let mut seq = 10;
    let accepted = apply(Some(bug().0), &accept, &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let declined = apply(Some(bug().0), &decline, &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let followed = |card: &Card, to, why| {
        platform_decided(card, to, why).map(|(events, folded)| (events, folded.decision))
    };
    let moved = |to, why| {
        Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(to),
            grounds: Grounds::Platform(Open::Known(why)),
        })
    };

    let no_yes = followed(&bug().0, Role::WaitingToStart, Why::Accepted);
    let no_no = followed(&bug().0, Role::Dropped, Why::Declined);
    let after_yes = followed(&accepted, Role::WaitingToStart, Why::Accepted);
    let after_no = followed(&declined, Role::Dropped, Why::Declined);

    assert_eq!(no_yes, Err(Code::BeforeAcceptance));
    assert_eq!(no_no, Err(Code::NoSuchMove));
    assert_eq!(
        after_yes,
        Ok((
            vec![
                moved(Role::WaitingToStart, Why::Accepted),
                Event::CardAssigned(CardAssigned {
                    engineer: ada(),
                    how: Open::Known(Assignment::RoundRobin),
                }),
            ],
            Decision::Accepted {
                brief_revision: None
            }
        ))
    );
    assert_eq!(
        after_no,
        Ok((
            vec![moved(Role::Dropped, Why::Declined)],
            Decision::Declined
        ))
    );
}

/// A duplicate decides nothing, on every path: the request goes on in the card that stays. The platform's move into dropped for `duplicate` and a close as a duplicate each need the card's link of the kind `duplicate`, and each leaves the card dropped and still awaiting a decision.
///
/// Scenario: on the bug, which awaits a decision in intake and has no link, the platform moves it into dropped for `duplicate`, and an engineer closes it as a duplicate. An engineer then links the card that it duplicates, and both are sent again.
///
/// Expected behavior:
/// - without the link, both are refused `no_link`;
/// - with it, the platform's move writes `card.moved` from intake into dropped for `duplicate`, and the close writes `card.closed` as a duplicate with no words; each card is then dropped and still awaits a decision.
#[test]
fn a_duplicate_decides_nothing_and_needs_its_link_on_every_path() {
    let close = Command::Close(Close {
        how: Closing::Duplicate,
        words: None,
    });
    let link = Command::Link(Link {
        link: id(20),
        kind: LinkKind::duplicate(),
        target: Target::Card(id(101)),
    });
    let mut seq = 10;
    let linked = apply(Some(bug().0), &link, &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let ended = |card: Card| (card.known_role(), card.decision);
    let by_the_platform = |card: &Card| {
        platform_decided(card, Role::Dropped, Why::Duplicate)
            .map(|(events, folded)| (events, ended(folded)))
    };
    let closed = |card: &Card| {
        decided(
            card,
            &close,
            &engineer(),
            Author::Person(PersonRole::Engineer),
        )
        .map(|(events, folded)| (events, ended(folded)))
    };
    let dropped = (Some(Role::Dropped), Decision::Awaited);

    let unlinked = [by_the_platform(&bug().0), closed(&bug().0)];
    let platforms = by_the_platform(&linked);
    let engineers = closed(&linked);

    assert_eq!(unlinked, [Err(Code::NoLink), Err(Code::NoLink)]);
    assert_eq!(
        platforms,
        Ok((
            vec![Event::CardMoved(CardMoved {
                from: Open::Known(Role::Intake),
                to: Open::Known(Role::Dropped),
                grounds: Grounds::Platform(Open::Known(Why::Duplicate)),
            })],
            dropped
        ))
    );
    assert_eq!(
        engineers,
        Ok((
            vec![Event::CardClosed(CardClosed {
                how: Open::Known(Closing::Duplicate),
                words: None,
            })],
            dropped
        ))
    );
}
