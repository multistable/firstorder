// SPDX-License-Identifier: Apache-2.0
//! The function that gave a card's step before `judge`, as it was.

use firstorder_flow_domain::{
    Begin, Decided, Ended, GATHERS_AT_MOST_SECONDS, GATHERS_FOR_SECONDS, Gate, Owed, Phase, Run,
    Situation, Step, Turn, Wake,
};
use wire::access::Kind;
use wire::board::{Holder, PlatformCommand, Role, Seq, Why};
use wire::flow::{Ending, Occasion, SessionNumber, TurnNumber};
use wire::{Open, Time};

/// Whether a card owed a turn, as the function before said it.
enum Due {
    /// It owed this turn.
    Begin(Begin),
    /// Its news gathered until then.
    Gathering(Time),
    /// It owed none.
    Nothing,
}

/// Returns the step as the function before `judge` gave it.
pub(super) fn step_before(run: &Run, situation: &Situation, now: Time) -> Step {
    over_limit(run, now)
        .or_else(|| stop(run, situation))
        .or_else(|| moved_for_begun(run, situation))
        .or_else(|| running(run))
        .or_else(|| hand_on(run))
        .or_else(|| owed_move(run, situation))
        .or_else(|| held(run, situation))
        .or_else(|| retire(run, situation))
        .unwrap_or_else(|| match due(run, situation, now) {
            Due::Begin(begin) => Step::Begin(begin),
            Due::Gathering(at) => Step::Wait { until: Some(at) },
            Due::Nothing => Step::Wait { until: None },
        })
}

/// The first row, as it was.
fn over_limit(run: &Run, now: Time) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => {
            running
                .limit()
                .filter(|limit| *limit <= now)
                .map(|_| Step::End {
                    turn: running.turn,
                    attempt: running.attempt,
                })
        }
        Turn::Settled(_) => None,
    }
}

/// The second row, as it was.
fn stop(run: &Run, situation: &Situation) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => {
                let telling = running.occasion == Open::Known(Occasion::Declined);
                let stops = (situation.closed && !telling)
                    || !program_holds(situation)
                    || turns_held(situation);
                stops.then_some(Step::Stop {
                    turn: running.turn,
                    attempt: running.attempt,
                })
            }
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// The third row, as it was.
fn moved_for_begun(run: &Run, situation: &Situation) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => running
                .first_claim
                .and_then(|_| offered(situation, Why::Begun)),
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// The fourth row, as it was.
fn running(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => Some(Step::Wait {
            until: running.limit(),
        }),
        Turn::Settled(_) => None,
    }
}

/// The fifth row, as it was.
fn hand_on(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Settled(Some(Ended {
            turn,
            session: _,
            occasion: _,
            how:
                Open::Known(
                    Ending::Lost
                    | Ending::OverDeadline
                    | Ending::Failed
                    | Ending::OutOfSteps
                    | Ending::OutOfMoney,
                )
                | Open::Unknown(_),
        })) => (!run.handed_on).then_some(Step::HandOn { turn: *turn }),
        Turn::Settled(
            Some(Ended {
                turn: _,
                session: _,
                occasion: _,
                how: Open::Known(Ending::Stopped | Ending::Completed),
            })
            | None,
        )
        | Turn::Running(_) => None,
    }
}

/// The sixth row, as it was.
fn owed_move(run: &Run, situation: &Situation) -> Option<Step> {
    [run.follows.decided(), run.follows.pulled()]
        .into_iter()
        .flatten()
        .find_map(|follow| offered(situation, follow.why()))
}

/// The seventh row, as it was.
fn held(run: &Run, situation: &Situation) -> Option<Step> {
    let open = !situation.closed && (!program_holds(situation) || turns_held(situation));
    let telling = situation.closed && turns_held(situation) && declining(run, situation).is_some();
    (open || telling).then_some(Step::Wait { until: None })
}

/// The eighth row, as it was.
fn retire(run: &Run, situation: &Situation) -> Option<Step> {
    (situation.closed && declining(run, situation).is_none()).then_some(Step::Retire)
}

/// Returns the move that the board offers for `why`, as it was.
fn offered(situation: &Situation, why: Why) -> Option<Step> {
    situation.offered.iter().find_map(|command| match command {
        PlatformCommand::Move { to, why: code } => (*code == why).then_some(Step::Move {
            to: *to,
            why: *code,
        }),
    })
}

/// Returns whether the program holds the card, as it was.
const fn program_holds(situation: &Situation) -> bool {
    match &situation.holder {
        Open::Known(Holder::Program) => true,
        Open::Known(Holder::Person { actor: _ } | Holder::NoOne) | Open::Unknown(_) => false,
    }
}

/// Returns whether a hold of turns stands, which the situation said in one word.
const fn turns_held(situation: &Situation) -> bool {
    !situation.turns_held_by.is_empty()
}

/// Returns the turn that the card owes, as it was.
fn due(run: &Run, situation: &Situation, now: Time) -> Due {
    if let Some((ended, kind)) = declining(run, situation) {
        return Due::Begin(Begin {
            turn: ended.turn.next(),
            session: ended.session,
            kind,
            occasion: Occasion::Declined,
        });
    }
    let Some(kind) = kind_of(run, situation) else {
        return Due::Nothing;
    };
    let found = run
        .sessions
        .iter()
        .rev()
        .find(|(_, session)| session.kind == Open::Known(kind));
    let turn = next_turn(&run.turn);
    let begin = |session, occasion| {
        Due::Begin(Begin {
            turn,
            session,
            kind,
            occasion,
        })
    };
    let new = || {
        run.sessions
            .last_key_value()
            .map_or(SessionNumber::FIRST, |(number, _)| number.next())
    };
    match (run.owed, again(run, kind), found) {
        (Some(Owed::Reopened), _, Some((number, _))) => begin(*number, Occasion::Reopened),
        (Some(Owed::Reopened), _, None) => begin(new(), Occasion::Reopened),
        (Some(Owed::Declined) | None, Some((session, occasion)), _) => begin(session, occasion),
        (Some(Owed::Declined) | None, None, None) => begin(new(), Occasion::First),
        (Some(Owed::Declined) | None, None, Some((number, session))) => {
            match gathered(&run.wakes, session.woken_through()) {
                Some(at) if at <= now => begin(*number, Occasion::News),
                Some(at) => Due::Gathering(at),
                None => Due::Nothing,
            }
        }
    }
}

/// Returns the turn that a stop ended and that is owed again, as it was.
fn again(run: &Run, kind: Kind) -> Option<(SessionNumber, Occasion)> {
    let ended = settled(&run.turn)?;
    let session = run.sessions.get(&ended.session)?;
    match (&ended.how, &ended.occasion) {
        (Open::Known(Ending::Stopped), Open::Known(occasion))
            if session.kind == Open::Known(kind) && *occasion != Occasion::Declined =>
        {
            Some((ended.session, *occasion))
        }
        (
            Open::Known(
                Ending::Stopped
                | Ending::Lost
                | Ending::Completed
                | Ending::OverDeadline
                | Ending::Failed
                | Ending::OutOfSteps
                | Ending::OutOfMoney,
            )
            | Open::Unknown(_),
            _,
        ) => None,
    }
}

/// Returns the last turn and its kind where a decline is to be told, as it was.
fn declining<'a>(run: &'a Run, situation: &Situation) -> Option<(&'a Ended, Kind)> {
    let stands = situation.decided == Decided::No;
    if !(stands && situation.closed && program_holds(situation)) {
        return None;
    }
    let ended = settled(&run.turn)?;
    let stopped_telling = ended.how == Open::Known(Ending::Stopped)
        && ended.occasion == Open::Known(Occasion::Declined);
    if !(run.owed == Some(Owed::Declined) || stopped_telling) {
        return None;
    }
    acted(run, ended).map(|kind| (ended, kind))
}

/// Returns the kind of the card's next turn, as it was.
fn kind_of(run: &Run, situation: &Situation) -> Option<Kind> {
    match &situation.role {
        Open::Known(Role::Intake | Role::WaitingForYes) => Some(Kind::Investigate),
        Open::Known(Role::WaitingToStart | Role::Working | Role::Landing) => working(situation),
        Open::Known(Role::NeedsPerson) => settled(&run.turn)
            .and_then(|ended| acted(run, ended))
            .filter(|kind| match kind {
                Kind::Build => working(situation) == Some(Kind::Build),
                Kind::Investigate => true,
            }),
        Open::Known(Role::AwaitingSignoff | Role::Done | Role::Dropped) | Open::Unknown(_) => None,
    }
}

/// Returns the kind that working gives, as it was.
const fn working(situation: &Situation) -> Option<Kind> {
    match (situation.gate, situation.decided) {
        (Gate::Ungated, Decided::Awaited | Decided::Yes | Decided::No) => Some(Kind::Investigate),
        (Gate::Gated | Gate::Untyped, Decided::Yes) => Some(Kind::Build),
        (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No) => None,
    }
}

/// Returns how the last turn ended, as it was.
const fn settled(turn: &Turn) -> Option<&Ended> {
    match turn {
        Turn::Settled(ended) => ended.as_ref(),
        Turn::Running(_) => None,
    }
}

/// Returns the kind that `ended` ran as, as it was.
fn acted(run: &Run, ended: &Ended) -> Option<Kind> {
    match run
        .sessions
        .get(&ended.session)
        .map(|session| &session.kind)
    {
        Some(Open::Known(kind)) => Some(*kind),
        Some(Open::Unknown(_)) | None => None,
    }
}

/// Returns the number of the next turn, as it was.
const fn next_turn(turn: &Turn) -> TurnNumber {
    match turn {
        Turn::Settled(Some(ended)) => ended.turn.next(),
        Turn::Settled(None) => TurnNumber::FIRST,
        Turn::Running(running) => running.turn.next(),
    }
}

/// Returns when news has gathered, as it was.
fn gathered(wakes: &[Wake], through: Seq) -> Option<Time> {
    let past = || {
        wakes
            .iter()
            .filter(|wake| wake.seq > through)
            .map(|wake| wake.at)
    };
    let first = past().min()?;
    let last = past().max()?;
    Some(
        last.plus_seconds(GATHERS_FOR_SECONDS)
            .min(first.plus_seconds(GATHERS_AT_MOST_SECONDS)),
    )
}
