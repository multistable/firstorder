// SPDX-License-Identifier: Apache-2.0
//! The step that `judge` gives, against the step that the function before it gave, which stands in `was`, for as long as the two are compared.

mod was;

use firstorder_flow_domain::{Decided, Gate, Reason, Run, Situation, judge};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Holder, Role, Via, Why};
use wire::flow::{Ending, Loss, Occasion, TurnStarted};
use wire::log::Event;

use crate::fixtures::{
    Log, at, claimed, duplicate, ended, heard, into, lost, newer_end, person, pull, sample,
    session, stopping, turn, unlinked,
};

use was::step_before;

/// What a generated log does next.
#[derive(Clone, Debug)]
enum Does {
    /// A turn starts, where none runs, in the session of its kind.
    Starts(Kind, Occasion),
    /// A turn starts, where none runs, of a kind and for an occasion that a newer program wrote.
    StartsNewer,
    /// A pool claims the attempt of the turn that runs.
    Claims,
    /// That attempt is heard to run.
    Hears,
    /// That attempt is lost, and the turn goes on with its next.
    Loses(Loss),
    /// The turn that runs is asked to stop.
    Stops,
    /// It ends so.
    Ends(Ending),
    /// It ends in a way that a newer program wrote.
    EndsNewer,
    /// Something else is written through this door, which no turn wrote.
    Writes(Via, Box<Event>),
}

/// Returns what a generated log may do at each of its lines.
fn doings() -> Vec<Does> {
    let mut doings = vec![
        Does::StartsNewer,
        Does::Claims,
        Does::Hears,
        Does::Stops,
        Does::EndsNewer,
    ];
    for kind in [Kind::Investigate, Kind::Build] {
        for occasion in [
            Occasion::First,
            Occasion::Declined,
            Occasion::Reopened,
            Occasion::News,
        ] {
            doings.push(Does::Starts(kind, occasion));
        }
    }
    doings.extend([Loss::Crashed, Loss::Preempted, Loss::Lapsed].map(Does::Loses));
    doings.extend(
        [
            Ending::Stopped,
            Ending::Lost,
            Ending::Completed,
            Ending::OverDeadline,
            Ending::Failed,
            Ending::OutOfSteps,
            Ending::OutOfMoney,
        ]
        .map(Does::Ends),
    );
    doings.extend(
        [
            "comment.added",
            "card.accepted",
            "card.declined",
            "card.reopened",
            "card.taken",
            "card.handed_back",
            "card.moved",
            "card.closed",
            "tag.removed",
        ]
        .map(|kind| Does::Writes(Via::Page, Box::new(sample(kind)))),
    );
    doings.extend(
        [
            sample("card.handed_on"),
            duplicate(1),
            unlinked(1),
            pull("pull.opened", 2),
            pull("pull.merged", 2),
            pull("pull.closed", 2),
        ]
        .map(|event| Does::Writes(Via::Engine, Box::new(event))),
    );
    doings
}

/// Returns the run that `doings` make, each a number of seconds after the one before it, and the time of the last. What a turn does is written of the turn that runs alone, and left out where none does.
fn made(doings: &[(Does, u32)]) -> (Run, u32) {
    let (mut log, mut now) = (Log::default(), 0);
    let (mut n, mut a, mut runs) = (0, 1, false);
    for (does, after) in doings {
        now += after;
        let mut start = |s, kind, occasion| {
            (n, a) = (n + 1, 1);
            Event::TurnStarted(TurnStarted {
                turn: turn(n),
                session: session(s),
                kind,
                occasion,
            })
        };
        let (event, goes_on) = match (does, runs) {
            (Does::Starts(kind, occasion), false) => {
                let s = match kind {
                    Kind::Investigate => 1,
                    Kind::Build => 2,
                };
                let event = start(s, Open::Known(*kind), Open::Known(*occasion));
                (event, true)
            }
            (Does::StartsNewer, false) => {
                let newer = || json!("newer");
                let event = start(3, Open::Unknown(newer()), Open::Unknown(newer()));
                (event, true)
            }
            (Does::Claims, true) => (claimed(n, a), true),
            (Does::Hears, true) => (heard(n, a), true),
            (Does::Loses(how), true) => {
                a += 1;
                (lost(n, a - 1, *how), true)
            }
            (Does::Stops, true) => (stopping(n, a), true),
            (Does::Ends(how), true) => (ended(n, a, *how), false),
            (Does::EndsNewer, true) => (newer_end(n, a, 1), false),
            (Does::Writes(via, event), true | false) => {
                log = log.by(*via, now, (**event).clone());
                continue;
            }
            (Does::Starts(_, _) | Does::StartsNewer, true)
            | (
                Does::Claims
                | Does::Hears
                | Does::Loses(_)
                | Does::Stops
                | Does::Ends(_)
                | Does::EndsNewer,
                false,
            ) => continue,
        };
        runs = goes_on;
        log = log.by(Via::Engine, now, event);
    }
    (log.run(), now)
}

/// Returns every situation: each role and one that a newer program wrote, under each holder and one that a newer program wrote, open and closed, held and not, of each decision and each word on the gate, offered no move, each of the platform's moves that a step may send, or all of them.
fn situations() -> Vec<Situation> {
    let newer = || json!("newer");
    let roles = [
        Role::Intake,
        Role::WaitingForYes,
        Role::WaitingToStart,
        Role::Working,
        Role::NeedsPerson,
        Role::AwaitingSignoff,
        Role::Landing,
        Role::Done,
        Role::Dropped,
    ]
    .map(Open::Known)
    .into_iter()
    .chain([Open::Unknown(newer())]);
    let holders = [
        Open::Known(Holder::Program),
        Open::Known(person()),
        Open::Known(Holder::NoOne),
        Open::Unknown(newer()),
    ];
    let moves = [
        into(Role::Working, Why::Begun),
        into(Role::WaitingToStart, Why::Accepted),
        into(Role::Dropped, Why::Declined),
        into(Role::Dropped, Why::Duplicate),
        into(Role::Landing, Why::PullOpened),
        into(Role::Done, Why::LastMerged),
    ];
    let mut offers = vec![vec![], moves.to_vec()];
    offers.extend(moves.map(|offer| vec![offer]));
    let mut situations = Vec::new();
    for role in roles {
        for holder in &holders {
            for (closed, held) in [(false, false), (false, true), (true, false), (true, true)] {
                for decided in [Decided::Awaited, Decided::Yes, Decided::No] {
                    for gate in [Gate::Gated, Gate::Ungated, Gate::Untyped] {
                        for offered in &offers {
                            situations.push(Situation {
                                role: role.clone(),
                                holder: holder.clone(),
                                closed,
                                turns_held_by: if held {
                                    vec!["paused".parse().unwrap()]
                                } else {
                                    vec![]
                                },
                                decided,
                                gate,
                                offered: offered.clone(),
                            });
                        }
                    }
                }
            }
        }
    }
    situations
}

/// How many runs are generated.
const RUNS: usize = 610;

/// How many of them the situations are shared out among, so that each run is judged under one situation of so many, and each situation meets one run of so many. It is a prime, so that the situations of one run differ in every part.
const SHARED_BY: usize = 61;

/// The step that `judge` gives is the step that the function before it gave, on each generated run, under every situation and at each time.
///
/// Scenario: 610 runs are generated with a fixed seed, each folded from fewer than 20 lines (of the log), drawn from every line that a step may turn on, less than 12 seconds apart. The 11 520 situations are shared out among each 61 runs that follow one another, about 189 to a run, so that each situation meets ten runs. Each pair is judged at the time of the run's last line, less than 40 seconds after it, and four hours after it, once the limit of a turn that was claimed has come.
///
/// Expected behavior:
/// - the two give the same step for each pair at each time;
/// - between them, the pairs reach every one of the 17 reasons.
#[test]
fn the_step_is_the_one_that_was_given_before() {
    let mut runner = TestRunner::deterministic();
    let doings = prop::collection::vec((prop::sample::select(doings()), 0..12_u32), 0..20);
    let situations = situations();
    let mut reached: Vec<Reason> = Vec::new();
    assert_eq!(situations.len(), 11_520);

    for n in 0..RUNS {
        let (run, last) = made(&doings.new_tree(&mut runner).unwrap().current());
        let later = (0..40_u32).new_tree(&mut runner).unwrap().current();
        for situation in situations.iter().skip(n % SHARED_BY).step_by(SHARED_BY) {
            for now in [last, last + later, last + 14_400].map(at) {
                let judged = judge(&run, situation, now);
                assert_eq!(
                    judged.step,
                    step_before(&run, situation, now),
                    "{run:?}, {situation:?}, {now:?}"
                );
                if !reached.contains(&judged.reason) {
                    reached.push(judged.reason);
                }
            }
        }
    }

    assert_eq!(reached.len(), 17, "{reached:?}");
}
