// SPDX-License-Identifier: Apache-2.0
//! The table of steps: each row gives its step where it is the first that holds, and the step is a function of the run, the situation and the time.

use std::collections::BTreeMap;

use firstorder_flow_domain::{Begin, Run, Session, Situation, Step, Wake, next_step};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Holder, Role, Why};
use wire::flow::{Ending, Occasion};

use crate::fixtures::{
    Log, at, attempt, begun, declined, ended, into, person, sample, seq, session, situation,
    started, stopping, turn,
};

/// One case of the table: its name, its log, its situation, and the step that it expects.
type Case = (&'static str, Log, Situation, Step);

/// Returns the cases where a turn runs: the first and the second rows.
fn turns_run() -> Vec<Case> {
    let going = Log::default().program(started(1, 1, Kind::Build));
    let stop = Step::Stop {
        turn: turn(1),
        attempt: attempt(1),
    };
    let held = Situation {
        turns_held: true,
        ..situation(Role::Working)
    };
    let telling = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("card.declined"))
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined));
    vec![
        (
            "a going turn on a card that a person took",
            going.clone(),
            Situation {
                holder: Open::Known(person()),
                ..situation(Role::Working)
            },
            stop,
        ),
        (
            "a going turn on a card that no one holds",
            going.clone(),
            Situation {
                holder: Open::Known(Holder::NoOne),
                ..situation(Role::Working)
            },
            stop,
        ),
        (
            "a going turn on a closed card",
            going.clone(),
            situation(Role::Done),
            stop,
        ),
        ("a going turn on a held card", going.clone(), held, stop),
        (
            "a stopping turn on a card that a person took",
            going.program(stopping(1, 1)),
            Situation {
                holder: Open::Known(person()),
                ..situation(Role::Working)
            },
            Step::Wait { until: None },
        ),
        (
            "a turn that tells a decline, on a dropped card",
            telling,
            declined(Role::Dropped),
            Step::Wait { until: None },
        ),
    ]
}

/// Returns the cases where no turn runs: the third row and those below it.
fn turns_settled() -> Vec<Case> {
    let lost = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Lost));
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let held = |role, offered| Situation {
        turns_held: true,
        slot_free: true,
        offered,
        ..situation(role)
    };
    vec![
        (
            "a lost turn's card, which a person took",
            lost,
            Situation {
                holder: Open::Known(person()),
                ..situation(Role::Working)
            },
            Step::HandOn { turn: turn(1) },
        ),
        (
            "an accepted card short of the gate, held",
            investigated.clone().person(0, sample("card.accepted")),
            held(
                Role::WaitingForYes,
                vec![
                    into(Role::WaitingToStart, Why::Accepted),
                    into(Role::Dropped, Why::Withdrawn),
                ],
            ),
            Step::Move {
                to: Role::WaitingToStart,
                why: Why::Accepted,
            },
        ),
        (
            "a held card that waits to start, with a free slot",
            investigated.clone(),
            held(Role::WaitingToStart, vec![into(Role::Working, Why::Begun)]),
            Step::Wait { until: None },
        ),
        (
            "a done card that owes nothing",
            investigated.clone().person(0, sample("comment.added")),
            situation(Role::Done),
            Step::Retire,
        ),
        (
            "a card that waits to start, with a free slot",
            investigated.clone(),
            Situation {
                slot_free: true,
                offered: vec![into(Role::Working, Why::Begun)],
                ..situation(Role::WaitingToStart)
            },
            Step::Move {
                to: Role::Working,
                why: Why::Begun,
            },
        ),
        (
            "an accepted card in working with no build session",
            investigated.clone(),
            situation(Role::Working),
            Step::Begin(Begin {
                turn: turn(2),
                session: session(2),
                kind: Kind::Build,
                occasion: Occasion::First,
            }),
        ),
        (
            "an investigated card that waits for a yes, with no news",
            investigated,
            situation(Role::WaitingForYes),
            Step::Wait { until: None },
        ),
    ]
}

/// Returns the cases where no turn runs and the card waits for a line (of the log), though it owes a turn or hears news: the fifth and the seventh rows.
fn cards_wait() -> Vec<Case> {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    vec![
        (
            "an open card that a person took, which owes a first session",
            Log::default(),
            Situation {
                holder: Open::Known(person()),
                ..situation(Role::Intake)
            },
            Step::Wait { until: None },
        ),
        (
            "a card that waits to start, with no slot free",
            investigated.person(0, sample("comment.added")),
            situation(Role::WaitingToStart),
            Step::Wait { until: None },
        ),
    ]
}

/// Each row of the table of steps gives its step where it is the first row that holds, over the rows below it that also hold.
///
/// Scenario: a build's turn goes on a card that a person took, on one that no one holds, on a closed card and on a held one; it stops on a taken card; an investigation's turn tells a decline on a dropped card; a build's turn ended lost on a card that a person took; an investigated card is accepted short of the gate while held; a held card waits to start with a slot free; a person took a card in intake that no turn worked; an investigated card waits to start with no slot free and hears a comment; a done card hears a comment; a card waits to start with a slot free, as do two more, one offered `begun` into another role and one offered no `begun`; an accepted card in working has no build session; an investigated card waits for a yes and hears nothing. The board offers `accepted` and `withdrawn` on the accepted card short of the gate, and `begun` on each card that waits to start with a slot free.
///
/// Expected behavior:
/// - the four going turns are stopped, though a turn runs and the first three cards also stand where a lower row waits or retires the run;
/// - the stopping turn and the decline's telling wait for their ends;
/// - the lost turn's card is handed on, though a person took it;
/// - the accepted card is moved into waiting to start, for `accepted`, though it is held;
/// - the held card that waits to start waits, though a slot is free;
/// - the card in intake that a person took waits, though it owes a first session; the card with no slot free waits, though it heard a comment;
/// - the done card retires its run, though it heard a comment;
/// - the card that waits to start moves into working, for `begun`; the one offered `begun` into another role moves into that role, as offered; the one offered no `begun` waits for no time;
/// - the accepted card in working begins turn 2, a build's first, in session 2;
/// - the card that waits for a yes waits, for no time.
#[test]
fn each_row_gives_its_step_where_it_is_the_first_that_holds() {
    for (name, log, situation, expected) in turns_run()
        .into_iter()
        .chain(turns_settled())
        .chain(begun_as_offered())
        .chain(cards_wait())
    {
        assert_eq!(
            next_step(&log.run(), &situation, at(60)),
            expected,
            "{name}"
        );
    }
}

/// A hold of turns stops turns in one sense, on an open card and a closed one: it stops a decline's telling that goes, and keeps one that is owed from beginning, until it no longer stands; a closed card that owes nothing retires its run under it.
///
/// Scenario: an investigated card is declined and dropped while a hold of turns stands on it: its telling goes; its telling is owed and has not begun; its telling was stopped. The hold is then lifted from the card whose telling was stopped. An investigated card, done, that owes nothing stands under the same hold. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the telling that goes is stopped, turn 2 at its first attempt;
/// - the card that owes its telling, and the one whose telling was stopped, wait for a line (of the log) while the hold stands;
/// - once the hold is lifted, the stopped telling begins again, as turn 3 in the investigation's session 1;
/// - the done card retires its run.
#[test]
fn a_hold_of_turns_stops_a_closed_cards_telling_until_it_lifts() {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let owed = investigated.clone().person(0, sample("card.declined"));
    let going = owed
        .clone()
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined));
    let stopped = going
        .clone()
        .program(stopping(2, 1))
        .program(ended(2, 1, Ending::Stopped));
    let held = |card: Situation| Situation {
        turns_held: true,
        ..card
    };
    let wait = Step::Wait { until: None };

    assert_eq!(
        next_step(&going.run(), &held(declined(Role::Dropped)), at(60)),
        Step::Stop {
            turn: turn(2),
            attempt: attempt(1),
        }
    );
    assert_eq!(
        next_step(&owed.run(), &held(declined(Role::Dropped)), at(60)),
        wait
    );
    assert_eq!(
        next_step(&stopped.run(), &held(declined(Role::Dropped)), at(60)),
        wait
    );
    assert_eq!(
        next_step(&stopped.run(), &declined(Role::Dropped), at(60)),
        Step::Begin(Begin {
            turn: turn(3),
            session: session(1),
            kind: Kind::Investigate,
            occasion: Occasion::Declined,
        })
    );
    assert_eq!(
        next_step(&investigated.run(), &held(situation(Role::Done)), at(60)),
        Step::Retire
    );
}

/// Whether a card is closed is the board's reading of it, which its situation carries, and never the flow's own reading of its role.
///
/// Scenario: an investigated card that owes nothing, which the program holds, is asked its step a minute after noon twice: in a role that the program does not know, where the board reads it closed; and in done, where the board reads it open.
///
/// Expected behavior:
/// - the card that the board reads closed retires its run, though the program knows its role as none that closes a card;
/// - the card that the board reads open waits for a line (of the log), though its role is done.
#[test]
fn a_card_is_closed_as_the_board_reads_it_whatever_its_role() {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let closed = Situation {
        role: Open::Unknown(json!("newer")),
        closed: true,
        ..situation(Role::Working)
    };
    let open = Situation {
        closed: false,
        ..situation(Role::Done)
    };

    assert_eq!(
        next_step(&investigated.run(), &closed, at(60)),
        Step::Retire
    );
    assert_eq!(
        next_step(&investigated.run(), &open, at(60)),
        Step::Wait { until: None }
    );
}

/// Returns a run built from its parts: three sessions, an investigation's and two builds', given in `order`, and lines (of the log) of news that wake past the last build's start, given in the order of `wakes`.
fn built(order: [u32; 3], wakes: [(u64, u32); 3]) -> Run {
    let session_of = |n: u32| {
        let kind = if n == 1 {
            Kind::Investigate
        } else {
            Kind::Build
        };
        let kept = Session {
            kind: Open::Known(kind),
            read_through: None,
            last_start: seq(u64::from(n) * 2),
        };
        (session(n), kept)
    };
    let log = Log::default()
        .program(started(1, 3, Kind::Build))
        .program(ended(1, 1, Ending::Completed));
    Run {
        sessions: order
            .into_iter()
            .map(session_of)
            .collect::<BTreeMap<_, _>>(),
        wakes: wakes
            .into_iter()
            .map(|(n, s)| Wake {
                seq: seq(n),
                at: at(s),
            })
            .collect(),
        ..log.run()
    }
}

/// The step is a function of the run, the situation and the time alone: the same run, built from its parts in another order, gives the same step.
///
/// Scenario: an accepted card in working whose last turn ran in session 3 is built twice from its parts: its sessions, an investigation's numbered 1 and builds' numbered 2 and 3, in the order 1, 2, 3 and then 3, 2, 1; and its lines (of the log) of news that wake, two past session 3's last start, written at noon and 8 seconds after, and one before it, written 30 seconds after, in their order and then reversed. Each is asked its step 9 and 15 seconds after noon, and 18.
///
/// Expected behavior:
/// - at 9 seconds, both wait until 18 seconds after noon, ten seconds after the last line (of the log) that wakes session 3;
/// - at 15 seconds, both wait the same, and at 18 seconds both begin turn 2, for news, in session 3.
#[test]
fn the_same_inputs_built_in_another_order_give_the_same_step() {
    let forward = built([1, 2, 3], [(5, 30), (7, 0), (8, 8)]);
    let backward = built([3, 2, 1], [(8, 8), (7, 0), (5, 30)]);
    let card = situation(Role::Working);

    for now in [9, 15] {
        assert_eq!(
            next_step(&forward, &card, at(now)),
            Step::Wait {
                until: Some(at(18))
            }
        );
        assert_eq!(
            next_step(&forward, &card, at(now)),
            next_step(&backward, &card, at(now))
        );
    }
    let begin = Step::Begin(Begin {
        turn: turn(2),
        session: session(3),
        kind: Kind::Build,
        occasion: Occasion::News,
    });
    assert_eq!(next_step(&forward, &card, at(18)), begin);
    assert_eq!(next_step(&backward, &card, at(18)), begin);
}

/// Returns the cases of an investigated card that waits to start with a free slot, on which the board offers `begun` into another role than working, or offers no `begun`.
fn begun_as_offered() -> Vec<Case> {
    let investigated = || {
        Log::default()
            .program(started(1, 1, Kind::Investigate))
            .program(ended(1, 1, Ending::Completed))
    };
    vec![
        (
            "a card that waits to start, with a free slot, offered `begun` into the role that the board says",
            investigated(),
            Situation {
                slot_free: true,
                offered: vec![into(Role::NeedsPerson, Why::Begun)],
                ..situation(Role::WaitingToStart)
            },
            Step::Move {
                to: Role::NeedsPerson,
                why: Why::Begun,
            },
        ),
        (
            "a card that waits to start, with a free slot, and no `begun` offered",
            investigated(),
            Situation {
                slot_free: true,
                ..situation(Role::WaitingToStart)
            },
            Step::Wait { until: None },
        ),
    ]
}
