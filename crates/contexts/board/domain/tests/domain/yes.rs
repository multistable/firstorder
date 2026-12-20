// SPDX-License-Identifier: Apache-2.0
//! A yes and a no, through `decide`: one judgement of a yes, whether a move or `accept` brings it, a turn that never declines, a tag that says that no one accepts, and a person's citation, which only has to stand on the card.

#[cfg(test)]
mod matrix;

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Author, Card, Decision, Declared, Given, Setter, TagType, decide, evolve,
};
use serde_json::json;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Assignment, CardAccepted, CardAssigned, CardDeclined, CardMoved, Check, CheckState,
    CheckWaived, Command, Comment, CommentId, Decline, Event, Grounds, Holder, Move, Reopen, Role,
    Subject, Tag, TagAdded, Waive, Why,
};
use wire::{Code, Open};

use crate::acts::to;
use crate::fixtures::{
    ada, apply, bug, decided, declared, engineer, entry, given, grace, id, now, person,
    platform_decided, reporter, turn,
};

/// One judgement of a yes holds for every caller and both ways of saying it: a tag that says that no one accepts a card refuses a turn's cited move and its `accept`, and a person's drag and `accept`, until a person takes the card over; it refuses no decline.
///
/// Scenario: the bug of [`commented`] carries the tag `held`, whose acceptance is no one's. A build's turn moves it into waiting to start, and accepts it, citing the engineer's comment 33; an engineer drags it there, accepts it and declines it. Then grace takes the card over, and the engineer drags it and accepts it.
///
/// Expected behavior:
/// - the turn's move and `accept`, and the engineer's drag and `accept`, are refused `not_yours`;
/// - the engineer's decline is written;
/// - once grace holds the card, the drag and the `accept` are written.
#[test]
fn a_tag_that_says_no_one_accepts_refuses_every_yes_until_a_person_holds_the_card() {
    let mut nobody = Given {
        cited: Some(Author::Person(PersonRole::Engineer)),
        ..given()
    };
    let held = Declared {
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    nobody.tags.insert("held".parse().unwrap(), held);
    let mut card = commented();
    card.tags.insert(
        "held".parse().unwrap(),
        TagAdded {
            name: "held".parse().unwrap(),
            plain: false,
        },
    );
    let held_by_grace = Card {
        holder: Open::Known(Holder::Person { actor: grace() }),
        ..card.clone()
    };
    let first = NonZeroU32::MIN;
    let accept = |cites| {
        Command::Accept(Accept {
            brief_revision: first,
            cites,
        })
    };
    let decline = Command::Decline(Decline {
        brief_revision: first,
        cites: None,
        reason: "Not ours to fix.".to_owned(),
    });
    let cited = Command::Move(Move {
        to: Role::WaitingToStart,
        cites: Some(id(33)),
    });
    let build = turn(Kind::Build, Attempt::Live);
    let cases = [
        (&card, cited, &build, "not_yours"),
        (&card, accept(Some(id(33))), &build, "not_yours"),
        (&card, to(Role::WaitingToStart), &engineer(), "not_yours"),
        (&card, accept(None), &engineer(), "not_yours"),
        (&card, decline, &engineer(), "ok"),
        (&held_by_grace, to(Role::WaitingToStart), &engineer(), "ok"),
        (&held_by_grace, accept(None), &engineer(), "ok"),
    ];

    for (on, command, caller, expected) in cases {
        let met = match decide(Some(on), &command, caller, &nobody, now()) {
            Ok(_) => "ok".to_owned(),
            Err(refusal) => json!(refusal.code()).as_str().unwrap().to_owned(),
        };

        assert_eq!(met, expected, "{command:?} by {caller:?}");
    }
}

/// Returns the bug in intake with three comments: 31 by an owner who is not among the round robin's engineers, 32 by the reporter and 33 by the engineer ada.
fn commented() -> Card {
    let mut seq = 1;
    let mut card = Some(bug().0);
    let authors = [
        (31, person(id(5), PersonRole::Owner)),
        (32, person(reporter(), PersonRole::Reporter)),
        (33, engineer()),
    ];
    for (n, author) in authors {
        let said = Command::Comment(Comment {
            comment: id(n),
            body: "Go ahead with it.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        });
        card = apply(card, &said, &author, now(), &mut seq).0;
    }
    card.unwrap()
}

/// Returns a move into `to` that cites comment `n`.
fn cited_move(to: Role, n: u128) -> Command {
    Command::Move(Move {
        to,
        cites: Some(id(n)),
    })
}

/// Returns an acceptance at the first revision of the brief that cites comment `n`.
fn cited_accept(n: u128) -> Command {
    Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: Some(id(n)),
    })
}

/// Returns a decline at the first revision of the brief, citing `cites`, for the reason that the reporter withdrew the card.
fn turns_decline(cites: Option<CommentId>) -> Command {
    Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        cites,
        reason: "The reporter withdrew it.".to_owned(),
    })
}

/// Returns `card.moved` from intake into `to`, on comment `n`.
fn moved_on(to: Role, n: u128) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(to),
        grounds: Grounds::Cited(id(n)),
    })
}

/// Returns what `command` by `caller`, citing words of the sort `by`, writes on the bug of [`commented`], and the decision of the card that it folds into; or the code of its refusal.
fn met(command: &Command, caller: &Caller, by: Author) -> Result<(Vec<Event>, Decision), Code> {
    decided(&commented(), command, caller, by).map(|(events, folded)| (events, folded.decision))
}

/// Returns an engineer's laptop.
fn laptop() -> Caller {
    Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    }
}

/// One yes is judged alike whether it comes as a move or as `accept`, and each writes its own event: an owner's words count as an engineer's by their role, whether or not the round robin lists them, and a laptop's session never says yes, citing or not.
///
/// Scenario: the bug in intake carries an owner's comment 31, the reporter's 32 and an engineer's 33. A build's turn cites the owner's words, then the reporter's, to accept the card, by a move into waiting to start and by `accept`; an engineer's laptop cites the engineer's words to accept it, both ways.
///
/// Expected behavior:
/// - the turn citing the owner by a move writes `card.moved` on comment 31 and `card.assigned` of ada by the round robin; by `accept`, `card.accepted` citing comment 31 at no brief; each folds into a card accepted at no brief;
/// - the turn citing the reporter is refused `not_an_engineer`, both ways;
/// - the laptop is refused `person_only`, both ways.
#[test]
fn one_yes_is_judged_alike_by_a_move_and_by_accept() {
    let build = turn(Kind::Build, Attempt::Live);
    let owner = Author::Person(PersonRole::Owner);
    let reporters = Author::Person(PersonRole::Reporter);
    let engineers = Author::Person(PersonRole::Engineer);
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    let assigned = Event::CardAssigned(CardAssigned {
        engineer: ada(),
        how: Open::Known(Assignment::RoundRobin),
    });
    let accepted = Event::CardAccepted(CardAccepted {
        brief_revision: None,
        cites: Some(id(31)),
    });

    let by_a_move = met(&cited_move(Role::WaitingToStart, 31), &build, owner);
    let by_accept = met(&cited_accept(31), &build, owner);
    let refused = [
        met(&cited_move(Role::WaitingToStart, 32), &build, reporters),
        met(&cited_accept(32), &build, reporters),
        met(&cited_move(Role::WaitingToStart, 33), &laptop(), engineers),
        met(&cited_accept(33), &laptop(), engineers),
    ];

    assert_eq!(
        by_a_move,
        Ok((vec![moved_on(Role::WaitingToStart, 31), assigned], yes))
    );
    assert_eq!(by_accept, Ok((vec![accepted], yes)));
    assert_eq!(
        refused,
        [
            Err(Code::NotAnEngineer),
            Err(Code::NotAnEngineer),
            Err(Code::PersonOnly),
            Err(Code::PersonOnly),
        ]
    );
}

/// A turn never declines, citing or not: its move into dropped that cites the reporter's words is their withdrawal, and its `decline` is refused. A laptop's session never declines either.
///
/// Scenario: the bug in intake carries the reporter's comment 32 and an engineer's 33. A build's turn moves it into dropped citing the reporter's words, and sends `decline` citing them and citing nothing; an engineer's laptop cites the engineer's words to decline it, by a move into dropped and by `decline`.
///
/// Expected behavior:
/// - the turn's move writes `card.moved` on comment 32 alone, and the card that it folds into still awaits a decision;
/// - the turn's `decline` is refused `person_only`, both times;
/// - the laptop is refused `person_only`, both ways.
#[test]
fn a_turn_never_declines_and_its_move_on_the_reporters_words_withdraws() {
    let build = turn(Kind::Build, Attempt::Live);
    let reporters = Author::Person(PersonRole::Reporter);
    let engineers = Author::Person(PersonRole::Engineer);

    let withdrawn = met(&cited_move(Role::Dropped, 32), &build, reporters);
    let refused = [
        met(&turns_decline(Some(id(32))), &build, reporters),
        met(&turns_decline(None), &build, reporters),
        met(&cited_move(Role::Dropped, 33), &laptop(), engineers),
        met(&turns_decline(Some(id(33))), &laptop(), engineers),
    ];

    assert_eq!(
        withdrawn,
        Ok((vec![moved_on(Role::Dropped, 32)], Decision::Awaited))
    );
    assert_eq!(
        refused,
        [
            Err(Code::PersonOnly),
            Err(Code::PersonOnly),
            Err(Code::PersonOnly),
            Err(Code::PersonOnly),
        ]
    );
}

/// Returns the bug of [`commented`], carrying the check `lint` as a build's turn set it, failing.
fn failing_lint() -> Card {
    let mut seq = 10;
    let failing = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Failed,
        detail: None,
        url: None,
    });
    let build = turn(Kind::Build, Attempt::Live);
    apply(Some(commented()), &failing, &build, now(), &mut seq)
        .0
        .unwrap()
}

/// Returns a move into working, an acceptance, a decline and a waiver of `lint`, each citing comment `n`.
fn cited_acts(n: u128) -> [Command; 4] {
    let first = NonZeroU32::MIN;
    [
        Command::Move(Move {
            to: Role::Working,
            cites: Some(id(n)),
        }),
        Command::Accept(Accept {
            brief_revision: first,
            cites: Some(id(n)),
        }),
        Command::Decline(Decline {
            brief_revision: first,
            cites: Some(id(n)),
            reason: "Not ours to fix.".to_owned(),
        }),
        Command::Waive(Waive {
            check: "lint".parse().unwrap(),
            subject: Subject::Card,
            reason: "It runs in the nightly job.".to_owned(),
            cites: Some(id(n)),
        }),
    ]
}

/// A person acts by their own right: a comment that they cite must stand on the card, and is never written as the grounds of their act.
///
/// Scenario: the bug in intake carries the engineer's comment 33 and the check `lint`, which a build's turn set failing. The engineer moves it into working, accepts it, declines it and waives `lint`, each citing comment 33, then each citing comment 99, which is not on the card.
///
/// Expected behavior:
/// - citing comment 33, the move writes `card.moved` on the engineer's own grounds, the acceptance `card.accepted` and the waiver `check.waived`, each with no citation, and the decline `card.declined` with none;
/// - citing comment 99, each of the four is refused `not_on_card`.
#[test]
fn a_persons_citation_must_stand_on_the_card_and_their_grounds_are_their_own() {
    let card = failing_lint();
    let written = |command: &Command| -> Vec<Event> {
        decide(Some(&card), command, &engineer(), &given(), now())
            .unwrap()
            .into_iter()
            .map(|line| line.event)
            .collect()
    };
    let [moving, accepting, declining, waiving] = cited_acts(33);

    assert_eq!(
        written(&moving),
        [Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Working),
            grounds: Grounds::Own,
        })]
    );
    assert_eq!(
        written(&accepting),
        [Event::CardAccepted(CardAccepted {
            brief_revision: None,
            cites: None,
        })]
    );
    assert_eq!(
        written(&declining),
        [Event::CardDeclined(CardDeclined {
            brief_revision: None,
            cites: None,
            reason: "Not ours to fix.".to_owned(),
        })]
    );
    assert_eq!(
        written(&waiving),
        [Event::CheckWaived(CheckWaived {
            check: "lint".parse().unwrap(),
            subject: Open::Known(Subject::Card),
            reason: "It runs in the nightly job.".to_owned(),
            cites: None,
        })]
    );
    for command in cited_acts(99) {
        let refused = decide(Some(&card), &command, &engineer(), &given(), now());

        assert_eq!(refused.unwrap_err().code(), Code::NotOnCard, "{command:?}");
    }
}

/// Returns the kinds of what `command` by `caller` writes on `card`, decided with `given`, and the card that they fold into; or the code of its refusal.
fn step(
    card: &Card,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<(Vec<&'static str>, Card), Code> {
    let written =
        decide(Some(card), command, caller, given, now()).map_err(|refused| refused.code())?;
    let kinds = written.iter().map(|line| line.event.kind()).collect();
    let folded = written
        .iter()
        .zip(20_u64..)
        .fold(card.clone(), |card, (line, seq)| {
            evolve(Some(card), &entry(seq, caller, now(), &line.event)).unwrap()
        });
    Ok((kinds, folded))
}

/// A tag's setter sets all that the tag carries, as the policy declares it, its word on the type's gate and on who accepts among it: board holds a caller to the policy's setters without judging them. So a kind of turn that the policy names a setter of a tag that says that a bug waits for no yes lifts the gate by adding it, and one that it names a setter of a tag that says that no one accepts stops every yes.
///
/// Scenario: the board's bugs wait for a yes; the tag `quick` says that a bug waits for none, and `held` that no one accepts; a build's turns set both. On the bug in intake, the turn moves it into working; it tags it `quick`, then moves it into working again. On the bug in intake, the turn tags it `held`, and an engineer then accepts it.
///
/// Expected behavior:
/// - the first move is refused `before_acceptance`;
/// - the tag writes `tag.added`, and the second move writes `card.moved` and `card.assigned`, and leaves the card in working with nothing decided;
/// - the tag `held` writes `tag.added`, and the engineer's `accept` is refused `not_yours`.
#[test]
fn a_tags_setter_sets_its_word_on_the_gate_and_on_who_accepts() {
    let mut given = given();
    let build = turn(Kind::Build, Attempt::Live);
    let quick = Declared {
        setters: vec![Setter::Kind(Kind::Build)],
        card_type: Some(TagType {
            is: "bug".parse().unwrap(),
            gated: Some(false),
        }),
        ..declared()
    };
    let held = Declared {
        setters: vec![Setter::Kind(Kind::Build)],
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    given.tags.insert("quick".parse().unwrap(), quick);
    given.tags.insert("held".parse().unwrap(), held);
    let tag = |name: &str| {
        Command::Tag(Tag {
            name: name.parse().unwrap(),
        })
    };
    let working = Command::Move(Move {
        to: Role::Working,
        cites: None,
    });
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });
    let waiting = bug().0;

    let before = step(&waiting, &working, &build, &given).map(|(kinds, _)| kinds);
    let (tagged, quick_card) = step(&waiting, &tag("quick"), &build, &given).unwrap();
    let (begun, begun_card) = step(&quick_card, &working, &build, &given).unwrap();
    let (stopped, held_card) = step(&waiting, &tag("held"), &build, &given).unwrap();
    let accepted = step(&held_card, &accept, &engineer(), &given).map(|(kinds, _)| kinds);

    assert_eq!(before, Err(Code::BeforeAcceptance));
    assert_eq!(tagged, ["tag.added"]);
    assert_eq!(begun, ["card.moved", "card.assigned"]);
    assert_eq!(
        (begun_card.known_role(), begun_card.decision),
        (Some(Role::Working), Decision::Awaited)
    );
    assert_eq!(stopped, ["tag.added"]);
    assert_eq!(accepted, Err(Code::NotYours));
}

/// A reopen unsets nothing: a card that comes back from dropped carries what was decided, by a reopen as by a drag, so after a no a person alone says yes, and a turn citing an engineer's words from before the no is refused on both paths.
///
/// Scenario: ada declines the bug of [`commented`], and the platform's `declined` move takes it into dropped. Ada reopens one copy and drags another back into intake. On each, a build's turn cites ada's comment 33 to accept the card, by a move into waiting to start and by `accept`; then ada accepts it.
///
/// Expected behavior:
/// - each card is in intake and still declined;
/// - the turn is refused `person_acceptance` by the move and `person_only` by `accept`, on both;
/// - ada's `accept` writes `card.accepted` and folds into a card accepted at no brief, on both.
#[test]
fn a_reopen_unsets_nothing_so_a_turn_never_accepts_a_card_back_from_a_no() {
    let mut seq = 10;
    let declined = apply(
        Some(commented()),
        &turns_decline(None),
        &engineer(),
        now(),
        &mut seq,
    )
    .0
    .unwrap();
    let dropped = platform_decided(&declined, Role::Dropped, Why::Declined)
        .unwrap()
        .1;
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let back = Command::Move(Move {
        to: Role::Intake,
        cites: None,
    });
    let cards = [reopen, back].map(|command| {
        apply(
            Some(dropped.clone()),
            &command,
            &engineer(),
            now(),
            &mut seq,
        )
        .0
        .unwrap()
    });
    let build = turn(Kind::Build, Attempt::Live);
    let by = Author::Person(PersonRole::Engineer);
    let yes = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });

    let met: Vec<_> = cards
        .iter()
        .map(|card| {
            (
                (card.known_role(), card.decision),
                decided(card, &cited_move(Role::WaitingToStart, 33), &build, by).err(),
                decided(card, &cited_accept(33), &build, by).err(),
                decided(card, &yes, &engineer(), by).map(|(events, folded)| {
                    let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
                    (kinds, folded.decision)
                }),
            )
        })
        .collect();

    let after = (
        (Some(Role::Intake), Decision::Declined),
        Some(Code::PersonAcceptance),
        Some(Code::PersonOnly),
        Ok((
            vec!["card.accepted"],
            Decision::Accepted {
                brief_revision: None,
            },
        )),
    );
    assert_eq!(met, [after.clone(), after]);
}
