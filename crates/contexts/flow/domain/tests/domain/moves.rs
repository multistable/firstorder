// SPDX-License-Identifier: Apache-2.0
//! The platform's moves that a yes, a no or a duplicate link calls for, and that a held card's pulls call for, each following its line (of the log) once, and the hand-on that a lost turn owes, once.

use firstorder_flow_domain::{Begin, Situation, Step, next_step};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, Holder, Role, Why};
use wire::flow::{Ending, Occasion};

use crate::fixtures::{
    Log, at, declined, duplicate, ended, moved, person, platform, pull, sample, session, situation,
    started, turn, unlinked,
};

/// Returns a log in which an investigation ran its first turn in session 1.
fn investigated() -> Log {
    Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
}

/// Returns the step that moves a card into `to`, for `why`.
fn moving(to: Role, why: Why) -> Step {
    Step::Move { to, why }
}

/// Returns the step that begins turn 2 in session `s`, of `kind`, for `occasion`.
fn second(s: u32, kind: Kind, occasion: Occasion) -> Step {
    Step::Begin(Begin {
        turn: turn(2),
        session: session(s),
        kind,
        occasion,
    })
}

/// The platform's move that a yes, a no or a duplicate link calls for follows its line (of the log) once, while the card stands short of the gate and no person holds it, and a later such line takes its place; the duplicate's move, while a link of that kind stands on the card.
///
/// Scenario: an investigated card in waiting for a yes is accepted; declined; accepted while a person holds it; accepted while no one does; accepted, moved by the program into waiting to start, and moved back into intake by a person at noon; accepted and then opened again into intake; accepted while it stands in working. A card in intake that no turn worked is linked as a duplicate by link 1; by links 1 and 2, of which link 1 is then removed, or link 2, or both; and by link 3 once both are removed, while a link of the kind `duplicate` stands on it wherever one was not removed. An investigated card in waiting for a yes is accepted and then declined while a person holds it, and handed back; linked as a duplicate and then accepted; accepted and then linked as a duplicate. Each is asked its step a minute after noon. Last, the run of a card accepted and then closed is read.
///
/// Expected behavior:
/// - the accepted card moves into waiting to start, for `accepted`; the declined one into dropped, for `declined`;
/// - each card on which a link of the kind `duplicate` stands moves into dropped, for `duplicate`, whichever link was removed; the card whose links were both removed is offered no move, and begins its investigation's first turn, as turn 1 in session 1;
/// - the card accepted, declined and handed back moves for `declined`; the card linked and then accepted moves for `accepted`; the card accepted and then linked moves for `duplicate`: the later line takes the place of the earlier;
/// - the card that a person holds waits for no time; the one that no one holds moves for `accepted`;
/// - the card moved back begins the investigation's second turn, for the news of its move; once opened again, the card begins its reopen's turn; the card in working begins a build's first session: none moves for the yes;
/// - an accepted card that then closed owes no move.
#[test]
fn the_platforms_move_follows_its_line_of_the_log_once() {
    let held = |holder| Situation {
        holder: Open::Known(holder),
        ..situation(Role::WaitingForYes)
    };
    let accepted = investigated().person(0, sample("card.accepted"));
    let cases: [Case; 7] = [
        (
            "accepted",
            accepted.clone(),
            situation(Role::WaitingForYes),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "declined",
            investigated().person(0, sample("card.declined")),
            situation(Role::WaitingForYes),
            moving(Role::Dropped, Why::Declined),
        ),
        (
            "held by a person",
            accepted.clone(),
            held(person()),
            Step::Wait { until: None },
        ),
        (
            "held by no one",
            accepted.clone(),
            held(Holder::NoOne),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "moved, and moved back",
            accepted
                .clone()
                .program(platform(
                    Role::WaitingForYes,
                    Role::WaitingToStart,
                    Why::Accepted,
                ))
                .person(0, moved(Role::WaitingToStart, Role::Intake, Grounds::Own)),
            situation(Role::Intake),
            second(1, Kind::Investigate, Occasion::News),
        ),
        (
            "opened again",
            accepted.clone().person(0, sample("card.reopened")),
            situation(Role::Intake),
            second(1, Kind::Investigate, Occasion::Reopened),
        ),
        (
            "past the gate",
            accepted.clone(),
            situation(Role::Working),
            second(2, Kind::Build, Occasion::First),
        ),
    ];

    for (name, log, card, expected) in cases.into_iter().chain(duplicates()).chain(later_lines()) {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
    assert_eq!(
        accepted.person(0, sample("card.closed")).run().follows,
        None
    );
}

/// One case of the platform's moves: its name, its log, its situation, and the step that it expects.
type Case = (&'static str, Log, Situation, Step);

/// Returns the situation of a card in `role` on which a link of the kind `duplicate` stands.
fn linked(role: Role) -> Situation {
    Situation {
        duplicate_linked: true,
        ..situation(role)
    }
}

/// Returns the cases of duplicate links, on a card in intake that no turn worked: one added; two added, and either or both removed; and one added again once both are removed.
fn duplicates() -> [Case; 5] {
    let one = Log::default().person(0, duplicate(1));
    let two = one.clone().person(0, duplicate(2));
    let neither = two.clone().person(0, unlinked(1)).person(0, unlinked(2));
    let dropped = moving(Role::Dropped, Why::Duplicate);
    [
        ("a duplicate", one, linked(Role::Intake), dropped),
        (
            "two duplicates, the first removed",
            two.clone().person(0, unlinked(1)),
            linked(Role::Intake),
            dropped,
        ),
        (
            "two duplicates, the second removed",
            two.person(0, unlinked(2)),
            linked(Role::Intake),
            dropped,
        ),
        (
            "two duplicates, both removed",
            neither.clone(),
            situation(Role::Intake),
            Step::Begin(Begin {
                turn: turn(1),
                session: session(1),
                kind: Kind::Investigate,
                occasion: Occasion::First,
            }),
        ),
        (
            "linked again",
            neither.person(0, duplicate(3)),
            linked(Role::Intake),
            dropped,
        ),
    ]
}

/// Returns the cases of two lines (of the log) that each call for a move, on an investigated card in waiting for a yes: a yes and then a no while a person holds the card, which is then handed back; a duplicate link and then a yes; a yes and then a duplicate link.
fn later_lines() -> [Case; 3] {
    let accepted = || sample("card.accepted");
    [
        (
            "a yes, then a no, handed back",
            investigated()
                .person(0, sample("card.taken"))
                .person(0, accepted())
                .person(0, sample("card.declined"))
                .person(0, sample("card.handed_back")),
            declined(Role::WaitingForYes),
            moving(Role::Dropped, Why::Declined),
        ),
        (
            "a duplicate link, then a yes",
            investigated().person(0, duplicate(1)).person(0, accepted()),
            linked(Role::WaitingForYes),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "a yes, then a duplicate link",
            investigated().person(0, accepted()).person(0, duplicate(1)),
            linked(Role::WaitingForYes),
            moving(Role::Dropped, Why::Duplicate),
        ),
    ]
}

/// A card that a person holds moves into working, for `pull_opened`, once a pull of it opens before its work begins, and into done, for `last_merged`, once a merge leaves none of its pulls open; each follows its line (of the log) once.
///
/// Scenario: on a card that a person holds, the engine finds the pull of link 1 open; the card stands in intake, in waiting for a yes, in waiting to start and in working; in intake, the program holds it instead, or no one does; the platform moves it into working, and the person moves it back into waiting to start. The engine then finds that pull merged, on the card in working, in landing, in done, and in a role that the program does not know; with the pull of link 2 found open before the merge; found open and then closed, or its link removed, before it; and closed after it. A card whose pull is found merged with none found open before; one that the platform moved into done for the merge and a person opened again; and an investigated card that the program holds, in working, whose pull opened and merged. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - after the opening, the held card moves into working, for `pull_opened`, from intake, waiting for a yes and waiting to start; in working it waits for no time;
/// - in intake, the card that the program holds begins its investigation's first turn, as turn 1 in session 1, and the one that no one holds waits: neither moves;
/// - the card moved and moved back waits: the move followed its line (of the log) once;
/// - after the merge, the held card moves into done, for `last_merged`, from working and from landing, and where the other pull closed or its link was removed before the merge, and where no pull was found open before; in done it is retired;
/// - in the role that the program does not know, with the other pull open at the merge, and with the other pull closed only after the merge, the card waits: no merge left it with no pull open;
/// - the card opened again waits, and the card that the program holds begins a build's first session, as turn 2 in session 2: neither moves.
#[test]
fn a_held_card_moves_with_its_pull_requests() {
    let cases = openings().into_iter().chain(merges()).chain(second_pulls());
    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// Returns the log of a card on which the engine found the pull of link 1 open.
fn opened() -> Log {
    Log::default().program(pull("pull.opened", 1))
}

/// Returns the cases of a pull found open: on a card that a person holds, in intake, waiting for a yes, waiting to start and working; in intake, held by the program or by no one; and moved into working by the platform, then back by the person.
fn openings() -> [Case; 7] {
    let starts = moving(Role::Working, Why::PullOpened);
    let waits = Step::Wait { until: None };
    [
        ("opened, in intake", opened(), taken(Role::Intake), starts),
        (
            "opened, waiting for a yes",
            opened(),
            taken(Role::WaitingForYes),
            starts,
        ),
        (
            "opened, waiting to start",
            opened(),
            taken(Role::WaitingToStart),
            starts,
        ),
        ("opened, in working", opened(), taken(Role::Working), waits),
        (
            "opened, the program holding it",
            opened(),
            situation(Role::Intake),
            Step::Begin(Begin {
                turn: turn(1),
                session: session(1),
                kind: Kind::Investigate,
                occasion: Occasion::First,
            }),
        ),
        (
            "opened, no one holding it",
            opened(),
            Situation {
                holder: Open::Known(Holder::NoOne),
                ..situation(Role::Intake)
            },
            waits,
        ),
        (
            "opened, moved, and moved back",
            opened()
                .program(platform(Role::Intake, Role::Working, Why::PullOpened))
                .person(0, moved(Role::Working, Role::WaitingToStart, Grounds::Own)),
            taken(Role::WaitingToStart),
            waits,
        ),
    ]
}

/// Returns the cases of the one pull of a card found merged: on a card that a person holds, in working, landing, done and a role that the program does not know; with no pull found open before; moved into done and opened again; and on an investigated card that the program holds.
fn merges() -> [Case; 7] {
    let merged = opened().program(pull("pull.merged", 1));
    let ends = moving(Role::Done, Why::LastMerged);
    let waits = Step::Wait { until: None };
    [
        (
            "merged, in working",
            merged.clone(),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, in landing",
            merged.clone(),
            taken(Role::Landing),
            ends,
        ),
        (
            "merged, in done",
            merged.clone(),
            taken(Role::Done),
            Step::Retire,
        ),
        (
            "merged, in a role that the program does not know",
            merged.clone(),
            Situation {
                role: Open::Unknown(json!("newer")),
                ..taken(Role::Working)
            },
            waits,
        ),
        (
            "merged, none found open before",
            Log::default().program(pull("pull.merged", 1)),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, moved into done, and opened again",
            merged
                .program(platform(Role::Working, Role::Done, Why::LastMerged))
                .person(0, sample("card.reopened")),
            taken(Role::Working),
            waits,
        ),
        (
            "merged, the program holding it",
            investigated()
                .program(pull("pull.opened", 1))
                .program(pull("pull.merged", 1)),
            situation(Role::Working),
            second(2, Kind::Build, Occasion::First),
        ),
    ]
}

/// Returns the cases of a held card in working whose pull of link 1 is found merged, once the pull of link 2 was found open: that pull still open at the merge; closed, or its link removed, before it; or closed after it.
fn second_pulls() -> [Case; 4] {
    let two = opened().program(pull("pull.opened", 2));
    let ends = moving(Role::Done, Why::LastMerged);
    let waits = Step::Wait { until: None };
    [
        (
            "merged, another open",
            two.clone().program(pull("pull.merged", 1)),
            taken(Role::Working),
            waits,
        ),
        (
            "merged, the other closed before",
            two.clone()
                .program(pull("pull.closed", 2))
                .program(pull("pull.merged", 1)),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, the other's link removed before",
            two.clone()
                .person(0, unlinked(2))
                .program(pull("pull.merged", 1)),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, the other closed after",
            two.program(pull("pull.merged", 1))
                .program(pull("pull.closed", 2)),
            taken(Role::Working),
            waits,
        ),
    ]
}

/// Returns the situation of a card in `role` that a person holds.
fn taken(role: Role) -> Situation {
    Situation {
        holder: Open::Known(person()),
        ..situation(role)
    }
}

/// A turn that ended lost hands its card on to a person once, whoever holds the card, and the next turn's loss hands it on again.
///
/// Scenario: a build's first turn ends lost on a card in working that a person then took; the program hands the card on, and it stands in needs a person; a person comments, and the build's second turn starts and ends lost.
///
/// Expected behavior:
/// - after the first loss, the step hands the card on, for turn 1, though a person holds it;
/// - once handed on, the card waits for no time;
/// - after the second loss, the step hands it on again, for turn 2.
#[test]
fn a_lost_turn_hands_its_card_on_once() {
    let lost = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Lost));
    let taken = Situation {
        holder: Open::Known(person()),
        ..situation(Role::Working)
    };
    let handed = lost.clone().program(sample("card.handed_on"));
    let again = handed
        .clone()
        .person(0, sample("comment.added"))
        .program(started(2, 1, Kind::Build))
        .program(ended(2, 1, Ending::Lost));

    assert_eq!(
        next_step(&lost.run(), &taken, at(60)),
        Step::HandOn { turn: turn(1) }
    );
    assert_eq!(
        next_step(&handed.run(), &situation(Role::NeedsPerson), at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(
        next_step(&again.run(), &situation(Role::NeedsPerson), at(60)),
        Step::HandOn { turn: turn(2) }
    );
}
