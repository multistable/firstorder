// SPDX-License-Identifier: Apache-2.0
//! Law 88: what is told of a card is what the engine would do next with it, over any log, situation and store.

use firstorder_flow_domain::{
    Attempt, Decided, Follow, Gate, JudgedStep, KeptAttempt, Phase, PoolHeard, Running, Slots,
    Step, Turn, Unsaid, judge, judge_step,
};
use proptest::prelude::*;
use wire::access::Kind;
use wire::board::{Addressee, AskId, ConsultId, Grounds, Holder, Role, Via, Why as Code};
use wire::flow::{Ending, Loss, Occasion, StateCode, WaitsOn};
use wire::log::Event;
use wire::{Open, Time};

use super::{Card, NOW, new};
use crate::fixtures::{
    Log, at, begun, claimed, ended, into, kept, lost, moved, person, pull, sample, stopping,
};

/// Returns any one thing that is written about a card, by a person or not: a turn's line names the turn that runs next, or its last.
fn written() -> impl Strategy<Value = (Via, fn(u32) -> Event)> {
    let engine = |event: fn(u32) -> Event| Just((Via::Engine, event));
    let person = |event: fn(u32) -> Event| Just((Via::Page, event));
    prop_oneof![
        3 => engine(|n| begun(n, 1, Kind::Investigate, Occasion::First)),
        3 => engine(|n| begun(n, 2, Kind::Build, Occasion::News)),
        2 => engine(|n| begun(n, 1, Kind::Investigate, Occasion::Consulted)),
        1 => engine(|_| sample("consult.unanswered")),
        1 => engine(|_| sample("handover.given")),
        3 => engine(|n| claimed(n, 1)),
        1 => engine(|n| lost(n, 1, Loss::Preempted)),
        1 => engine(|n| stopping(n, 1)),
        2 => engine(|n| ended(n, 1, Ending::Completed)),
        1 => engine(|n| ended(n, 1, Ending::Stopped)),
        1 => engine(|n| ended(n, 1, Ending::Failed)),
        1 => engine(|_| sample("card.handed_on")),
        1 => engine(|_| pull("pull.opened", 1)),
        2 => engine(|_| pull("pull.merged", 1)),
        1 => person(|_| sample("card.accepted")),
        1 => person(|_| sample("card.declined")),
        1 => person(|_| sample("card.reopened")),
        2 => person(|_| sample("comment.added")),
        1 => person(|_| moved(Role::Working, Role::WaitingForYes, Grounds::Own)),
    ]
}

/// Returns any log of a card: its creation, and up to twelve lines after it, a minute apart, whose turns are numbered in their order.
fn logs() -> impl Strategy<Value = Log> {
    prop::collection::vec(written(), 0..12).prop_map(|lines| {
        let mut turn = 1;
        let mut log = new();
        for (minute, (via, event)) in (1..).zip(lines) {
            log = log.by(via, minute * 60, event(turn));
            turn = match log.run().turn {
                Turn::Running(running) => running.turn.to_string().parse().unwrap(),
                Turn::Settled(Some(ended)) => ended.turn.next().to_string().parse().unwrap(),
                Turn::Settled(None) => 1,
            };
        }
        log
    })
}

/// Returns any situation of a card of the log `log`, in any role that the program knows, with what else the board tells of it.
fn cards() -> impl Strategy<Value = Card> {
    let role = prop::sample::select(Role::ALL);
    let holder = prop_oneof![4 => Just(Holder::Program), 1 => Just(person())];
    let decided = prop::sample::select(vec![Decided::Awaited, Decided::Yes, Decided::No]);
    let gate = prop::sample::select(vec![Gate::Gated, Gate::Ungated, Gate::Untyped]);
    let offer = prop::sample::select(vec![
        None,
        Some(into(Role::Working, Code::Begun)),
        Some(into(Role::WaitingToStart, Code::Accepted)),
        Some(into(Role::Dropped, Code::Declined)),
        Some(into(Role::Done, Code::LastMerged)),
    ]);
    let marks = (
        prop::bool::weighted(0.2),
        prop::bool::weighted(0.2),
        prop::bool::weighted(0.2),
        prop::bool::weighted(0.3),
        prop::bool::ANY,
        prop::bool::weighted(0.5),
    );
    (logs(), role, holder, decided, gate, offer, marks).prop_map(
        |(
            log,
            role,
            holder,
            decided,
            gate,
            offer,
            (paused, asks, barred, consults, signs, answers),
        )| {
            let mut card = Card::new(log, role);
            card.situation.signoff_open = signs;
            card.situation.holder = Open::Known(holder);
            card.situation.decided = decided;
            card.situation.gate = gate;
            card.situation.offered.extend(offer);
            // The board settles a card's consult as it closes the card.
            let stands = consults && !card.situation.closed;
            card.situation.consult = stands.then(|| ConsultId::numbered(70));
            let held = answers.then(|| ConsultId::numbered(70));
            card.situation.held_answers = held.into_iter().collect();
            if paused {
                card = card.paused();
            }
            if asks {
                card.detail.asks = vec![(AskId::numbered(21), Addressee::Reporter.into())];
            }
            card.detail.barred_by = barred.then(|| "frozen".parse().unwrap());
            card
        },
    )
}

/// Returns any card with any store: an attempt of its last turn kept or not, heard of or not, stopped or lapsed where it is leaving, a pool, whose runner (of a pool) calls or not, or none, and a pause of its organisation or none.
fn known() -> impl Strategy<Value = Card> {
    let is = prop::sample::select(vec![
        None,
        Some(Attempt::Offered),
        Some(Attempt::Claimed),
        Some(Attempt::Started),
        Some(Attempt::Leaving),
    ]);
    let called = prop::option::weighted(0.9, 0..240_u32);
    let pool = prop::option::weighted(0.8, (0..2_u16, 0..2_u16, called));
    let pool = (pool, prop::bool::weighted(0.2));
    let left = (0..1_200_u32, 0..1_200_u32, prop::bool::ANY);
    (cards(), is, 1..3_u32, left, pool).prop_map(|(mut card, is, a, left, (pool, paused))| {
        let (quiet, asked, stops) = left;
        let leaves = is == Some(Attempt::Leaving);
        let turn = match card.log.run().turn {
            Turn::Running(running) => running.turn.to_string().parse().unwrap(),
            Turn::Settled(_) => 1,
        };
        card.unlogged.kept = is
            .map(|is| KeptAttempt {
                heard: (is != Attempt::Offered).then(|| at(NOW - quiet)),
                stopped: (leaves && stops).then(|| at(NOW - asked)),
                ..kept(turn, a, is)
            })
            .into_iter()
            .collect();
        card.unlogged.lapsed = (leaves && !stops).then(|| at(NOW - asked));
        card.unlogged.pool = pool.map(|(build, investigate, called)| PoolHeard {
            slots: Slots { build, investigate },
            heard: called.map(|s| at(NOW - s)),
        });
        if paused {
            card = card.in_a_paused_organisation();
        }
        card
    })
}

/// The codes of which one is told of a card whose next step is to wait.
const WAITS: [StateCode; 20] = [
    StateCode::Gathering,
    StateCode::InLine,
    StateCode::Offline,
    StateCode::NoRoom,
    StateCode::AtWork,
    StateCode::GoneQuiet,
    StateCode::Stopping,
    StateCode::Taken,
    StateCode::Paused,
    StateCode::AwaitsYes,
    StateCode::NobodyAccepts,
    StateCode::HasItsYes,
    StateCode::NoYes,
    StateCode::PutToAPerson,
    StateCode::AnswerHeld,
    StateCode::Asked,
    StateCode::HandedOn,
    StateCode::NothingNew,
    StateCode::AwaitsSignoff,
    StateCode::Landing,
];

/// Returns the codes of which one is told of a card whose turn is `turn`, where `judged` is what the engine would do next: this table, and nothing of the program's, says which. The lapse of an attempt whose turn is over is told of nobody, since no other is called for it.
const fn told_of(judged: &JudgedStep, turn: &Turn) -> &'static [StateCode] {
    match judged {
        JudgedStep::AttemptStands => &[StateCode::LastNotGone, StateCode::Offline],
        JudgedStep::NextUnoffered { until: _ } => {
            &[StateCode::AnotherCalled, StateCode::NowhereToRun]
        }
        JudgedStep::Lapsed {
            attempt: _,
            until: _,
        } => match turn {
            Turn::Running(Running {
                phase: Phase::Going,
                ..
            }) => &[StateCode::GoneQuiet, StateCode::Offline],
            Turn::Running(_) | Turn::Settled(_) => &WAITS,
        },
        JudgedStep::Taken(step) => match step {
            Step::Begin(begin) => match begin.occasion {
                Occasion::Declined => &[
                    StateCode::DeclineUntold,
                    StateCode::NowhereToRun,
                    StateCode::OrganisationPaused,
                ],
                // Where its pool has no slot for it, the consult goes unanswered instead.
                Occasion::Consulted => &[
                    StateCode::Calling,
                    StateCode::NowhereToRun,
                    StateCode::NextStepOwed,
                    StateCode::OrganisationPaused,
                ],
                Occasion::First
                | Occasion::Reopened
                | Occasion::News
                | Occasion::Unanswered
                | Occasion::Answered => &[
                    StateCode::Calling,
                    StateCode::NowhereToRun,
                    StateCode::OrganisationPaused,
                ],
            },
            Step::Stop {
                turn: _,
                attempt: _,
                cause: _,
            } => &[StateCode::Stopping, StateCode::Offline],
            Step::End {
                turn: _,
                attempt: _,
            }
            | Step::Unanswered { consult: _ }
            | Step::HandOn { turn: _ }
            | Step::Move { to: _, why: _ } => &[StateCode::NextStepOwed],
            Step::Retire => &[StateCode::Closed, StateCode::Taken],
            Step::Wait { until: _ } => &WAITS,
        },
    }
}

/// Returns whether nothing calls from the pool of `card`, where it has one, and nobody heard of an attempt of the card either: for two minutes its runner (of a pool), and any attempt that is kept, was not heard of, or never was.
fn is_offline(card: &Card) -> bool {
    let silent = |heard: Option<Time>| heard.is_none_or(|heard| heard <= at(NOW - 120));
    let pool = card.unlogged.pool.as_ref();
    let mut kept = card.unlogged.kept.iter();
    pool.is_some_and(|pool| silent(pool.heard)) && kept.all(|kept| silent(kept.heard))
}

/// Returns whether a pool has the attempt of the turn that runs on `card`, claimed and not known to be gone.
fn an_agent_has(card: &Card) -> bool {
    let running = match card.log.run().turn {
        Turn::Running(running) => running,
        Turn::Settled(_) => return false,
    };
    card.unlogged.kept.iter().any(|kept| {
        kept.is != Attempt::Offered
            && kept.attempt.turn == running.turn
            && kept.attempt.attempt == running.attempt
    })
}

proptest! {
    /// Whatever the engine would do next with a card, what is told of the card says so, and nothing is told that its next step denies.
    ///
    /// Scenario: any log of up to twelve lines, of turns that begin, are claimed, lost, stopped and end, of a pull that opens and merges, and of what people do; any role, holder, decision, gate, hold, consult, sign-off and offered move of the board's; and any store: an attempt kept or not, wherever it is, however long unheard of, and stopped or lapsed where it is leaving, a pool with slots or without, that calls or not, or none, and a pause of the organisation or none. The step is what the engine asks for: `judge`, and then `judge_step` on the attempts that are kept.
    ///
    /// Expected behavior:
    /// - the code that is told is one of those that the table above gives the step; where that begins a turn in a paused organisation, and only there, the pause is told, and `nowhere_to_run` is told of any other where there is no pool, and only there;
    /// - a card that waits for an attempt to be claimed, or to be gone, is told that the pool is offline where it is and nobody heard of the attempt for as long, and nowhere else, and then waits on an admin;
    /// - a card that is told as closed would be retired though the program held it, so that no hand-back brings anything; and of the closed cards one alone that a person holds is told as taken;
    /// - an open card that a person holds is told to wait for its sign-off only where that is open and a last merge still owes the card its end, and as taken only where one of the two is not so;
    /// - no card that carries its yes is told that it waits for one, or that nobody accepts it; and that it has its yes is told of none but one that carries it, and that it has none of none but one that does not, each with no tag by which nobody accepts it;
    /// - since when is never after the moment of the question;
    /// - nothing is unsaid but where the log and the store are at odds.
    #[test]
    fn whatever_the_engine_would_do_next_the_answer_says_so(card in known()) {
        let run = card.log.run();
        let step = judge(&run, &card.situation, at(NOW)).step;
        let judged = judge_step(step, &run, &card.unlogged.kept, at(NOW));

        match card.why() {
            Ok(why) => {
                let code = why.state.code();
                let codes = told_of(&judged, &run.turn);
                prop_assert!(codes.contains(&code), "{judged:?}: {code:?}");
                let begins = matches!(judged, JudgedStep::Taken(Step::Begin(_)));
                let paused = begins && card.unlogged.paused_since.is_some();
                prop_assert_eq!(code == StateCode::OrganisationPaused, paused);
                if codes.contains(&StateCode::NowhereToRun) && !paused {
                    prop_assert_eq!(code == StateCode::NowhereToRun, card.unlogged.pool.is_none());
                }
                let decided = card.situation.decided;
                let offline = is_offline(&card);
                if code == StateCode::Offline {
                    prop_assert!(offline);
                    prop_assert_eq!(why.state.waits_on(), Some(WaitsOn::Admin));
                }
                let waited_out = [StateCode::InLine, StateCode::LastNotGone, StateCode::GoneQuiet];
                let waited_out = waited_out.contains(&code)
                    || code == StateCode::Stopping && an_agent_has(&card);
                prop_assert!(!(offline && waited_out), "{code:?}");
                let mut back = card.situation.clone();
                back.holder = Open::Known(Holder::Program);
                let back = judge(&run, &back, at(NOW)).step;
                if card.situation.closed {
                    prop_assert!(!(code == StateCode::Closed && back != Step::Retire), "{back:?}");
                    prop_assert!(!(code == StateCode::Taken && back == Step::Retire));
                }
                let held = card.situation.holder == Open::Known(person());
                let merged = run.follows.pulled() == Some(Follow::LastMerged);
                let signs = card.situation.signoff_open;
                if code == StateCode::Taken {
                    prop_assert!(held && (card.situation.closed || !(merged && signs)));
                }
                if code == StateCode::AwaitsSignoff && held {
                    prop_assert!(merged && signs && !card.situation.closed);
                }
                let awaits = [StateCode::AwaitsYes, StateCode::NobodyAccepts];
                prop_assert!(!(awaits.contains(&code) && decided == Decided::Yes));
                if code == StateCode::HasItsYes {
                    prop_assert!(decided == Decided::Yes && card.detail.barred_by.is_none());
                }
                if code == StateCode::NoYes {
                    prop_assert!(decided != Decided::Yes && card.detail.barred_by.is_none());
                }
                prop_assert!(why.since.at <= at(NOW));
            }
            Err(unsaid) => prop_assert_eq!(unsaid, Unsaid::AtOdds),
        }
    }
}
