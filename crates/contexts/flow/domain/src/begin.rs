// SPDX-License-Identifier: Apache-2.0
//! The turn that a card owes: of which kind, for which occasion, in which session and numbered how.

use wire::access::Kind;
use wire::board::Role;
use wire::flow::{Ending, Occasion, SessionNumber, TurnNumber};
use wire::{Open, Time};

use crate::news::{Wake, gathered};
use crate::pool::Slots;
use crate::run::{AfterConsult, Owed, Run};
use crate::session::Session;
use crate::situation::{Decided, Gate, Reason, Situation};
use crate::turn::{Ended, Turn};

/// A turn to begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begin {
    /// Its number: the one after the card's last turn.
    pub turn: TurnNumber,
    /// The session that it runs in: the one of its kind with the greatest number, or a new one numbered past every session of the card.
    pub session: SessionNumber,
    /// Its kind.
    pub kind: Kind,
    /// Why it begins.
    pub occasion: Occasion,
}

impl Begin {
    /// Returns whether this is the investigation that a consult begins, and `slots`, those of the pool that the card's offers (of an attempt) go to, hold none of its kind: it then begins nowhere, and the consult goes unanswered. Any other turn is offered whatever the slots, and waits for one.
    #[must_use]
    pub fn finds_no_slot(&self, slots: Slots) -> bool {
        match self.occasion {
            Occasion::Consulted => {
                let of_its_kind = |(kind, count): &(Kind, u16)| *kind == self.kind && *count > 0;
                !slots.by_kind().iter().any(of_its_kind)
            }
            Occasion::First
            | Occasion::Declined
            | Occasion::Reopened
            | Occasion::News
            | Occasion::Unanswered
            | Occasion::Answered => false,
        }
    }
}

/// Whether a card owes a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Due {
    /// It owes this turn now.
    Begin(Begin),
    /// Its news gathers until then, and then owes a turn.
    Gathering(Time),
    /// It owes none, for this reason.
    Nothing(Reason),
}

/// Returns the turn that the card of `run` and `situation` owes at `now`: the telling of a decline where one is owed; else the investigation that a standing consult asks for, whatever the card's role; else, of the kind that its role gives, the first of a reopen, the build of a consult that was settled, the turn that a stop ended, a first turn, where the card had none but answering turns, and news that wakes. One build pays a reopen and a consult both, for the occasion of the reopen. Where the answer to the consult is held, the build that asked waits for it, though a stop ended it, and an opening again and news begin a build all the same: whatever build begins first pays it.
pub(crate) fn due(run: &Run, situation: &Situation, now: Time) -> Due {
    let turn = next_turn(&run.turn);
    if let Some((ended, kind)) = declining(run, situation) {
        return Due::Begin(Begin {
            turn,
            session: ended.session,
            kind,
            occasion: Occasion::Declined,
        });
    }
    let new = || {
        run.sessions
            .last_key_value()
            .map_or(SessionNumber::FIRST, |(number, _)| number.next())
    };
    if situation.consult.is_some() {
        let kind = Kind::Investigate;
        return Due::Begin(Begin {
            turn,
            session: latest(run, kind).map_or_else(new, |(number, _)| *number),
            kind,
            occasion: Occasion::Consulted,
        });
    }
    let kind = match kind_of(run, situation) {
        Ok(kind) => kind,
        Err(reason) => return Due::Nothing(reason),
    };
    let found = latest(run, kind);
    let own = found.map_or_else(new, |(number, _)| *number);
    let begin = |session, occasion| {
        Due::Begin(Begin {
            turn,
            session,
            kind,
            occasion,
        })
    };
    // A consult is a build's: what is owed once it was settled is a build, and waits for the
    // card's role to give one.
    let after_consult = run.after_consult.filter(|_| kind == Kind::Build);
    let held = after_consult.is_some_and(|after| is_held(after, situation));
    let owed = match run.owed {
        Some(Owed::Reopened) => Some(Occasion::Reopened),
        Some(Owed::Declined) | None => after_consult.filter(|_| !held).map(AfterConsult::occasion),
    };
    let through = found.and_then(|(_, session)| session.woken_through());
    match (owed, again(run, kind), through) {
        (Some(occasion), _, _) => begin(own, occasion),
        (None, Some((session, occasion)), _) => begin(session, occasion),
        (None, None, None) => begin(own, Occasion::First),
        (None, None, Some(through)) => match gathered(&run.wakes, through) {
            Some(at) if at <= now => begin(own, Occasion::News),
            Some(at) => Due::Gathering(at),
            None if held => Due::Nothing(Reason::AnswerHeld),
            None => Due::Nothing(Reason::NothingNew),
        },
    }
}

/// Returns whether the build that `after` owes waits for a person: it goes on with an answer whose comment an ask of the card still holds.
fn is_held(after: AfterConsult, situation: &Situation) -> bool {
    match after {
        AfterConsult::Unanswered => false,
        AfterConsult::Answered(consult) => situation.held_answers.contains(&consult),
    }
}

/// Returns the session of `kind` with the greatest number, which the card's next turn of that kind runs in, where it has one.
fn latest(run: &Run, kind: Kind) -> Option<(&SessionNumber, &Session)> {
    run.sessions
        .iter()
        .rev()
        .find(|(_, session)| session.kind == Open::Known(kind))
}

/// Returns the card's first line (of the log) of news that wakes the session that its next turn runs in, as its role gives the kind, where one does: the line that its gathering news, and the turn that it then owes, are owed since. None wakes a card that owes a turn again which a stop ended, since that one is owed whatever is said after.
pub(crate) fn unread<'a>(run: &'a Run, situation: &Situation) -> Option<&'a Wake> {
    let kind = kind_of(run, situation).ok()?;
    if again(run, kind).is_some() {
        return None;
    }
    let (_, session) = latest(run, kind)?;
    let through = session.woken_through()?;
    run.wakes.iter().find(|wake| wake.seq > through)
}

/// Returns the session and the occasion of the card's turn that acted last where a stop ended it and it ran as `kind`, an occasion that the program knows and no decline's telling: that turn is owed again, once nothing that stops a turn stands. A telling that a stop ended is owed by `declining` alone, on a closed card; an answering turn that a stop ended, by its consult, where that stands still; and the build that asked, by what its consult owes once it was settled, though its answer is held.
fn again(run: &Run, kind: Kind) -> Option<(SessionNumber, Occasion)> {
    // No other build began since that consult, since the start of any pays what it owes.
    if kind == Kind::Build && run.after_consult.is_some() {
        return None;
    }
    let ended = acted_last(run)?;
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

/// Returns the turn that acted last, and the kind that it ran as, where the card owes its reporter the telling of a decline: the reporter is still to be told of one, as [`untold`] says, and the program holds the card.
pub(crate) fn declining<'a>(run: &'a Run, situation: &Situation) -> Option<(&'a Ended, Kind)> {
    untold(run, situation).filter(|_| situation.program_holds())
}

/// Returns the turn that acted last, and the kind that it ran as, where the card's reporter is still to be told of a decline, whoever holds the card: a no came after the last turn that began to tell one, or a stop ended that turn; the card is closed and still carries the no; and a turn of a kind that the program knows ran on it.
pub(crate) fn untold<'a>(run: &'a Run, situation: &Situation) -> Option<(&'a Ended, Kind)> {
    if !(situation.closed && situation.decided == Decided::No) {
        return None;
    }
    let ended = acted_last(run)?;
    let stopped_telling = ended.how == Open::Known(Ending::Stopped)
        && ended.occasion == Open::Known(Occasion::Declined);
    if !(run.owed == Some(Owed::Declined) || stopped_telling) {
        return None;
    }
    ran_as(run, ended).map(|kind| (ended, kind))
}

/// Returns the kind of the card's next turn, as its role gives it. Waiting to start gives what working gives, since a card waits to start until a pool claims its turn. Needs a person gives the kind that acted last, but a build only where working would give one.
///
/// # Errors
///
/// The reason that the card owes no turn, where its role gives no kind.
fn kind_of(run: &Run, situation: &Situation) -> Result<Kind, Reason> {
    match &situation.role {
        Open::Known(Role::Intake | Role::WaitingForYes) => Ok(Kind::Investigate),
        Open::Known(Role::WaitingToStart | Role::Working | Role::Landing) => {
            working(situation).ok_or(Reason::NoYes)
        }
        Open::Known(Role::NeedsPerson) => acted_last(run)
            .and_then(|ended| ran_as(run, ended))
            .filter(|kind| match kind {
                Kind::Build => working(situation) == Some(Kind::Build),
                Kind::Investigate => true,
            })
            .ok_or(Reason::NeedsAPerson),
        Open::Known(Role::AwaitingSignoff) => Err(Reason::AwaitsSignoff),
        Open::Known(Role::Done | Role::Dropped) | Open::Unknown(_) => Err(Reason::RoleGivesNoTurn),
    }
}

/// Returns the kind that waiting to start, working and landing give, by the gate: an investigation where the card is ungated, and a build where it is gated or untyped and carries a yes; else none.
const fn working(situation: &Situation) -> Option<Kind> {
    match (situation.gate, situation.decided) {
        (Gate::Ungated, Decided::Awaited | Decided::Yes | Decided::No) => Some(Kind::Investigate),
        (Gate::Gated | Gate::Untyped, Decided::Yes) => Some(Kind::Build),
        (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No) => None,
    }
}

/// Returns how the card's turn that acted last ended, where no turn runs and one acted.
const fn acted_last(run: &Run) -> Option<&Ended> {
    match &run.turn {
        Turn::Settled(_) => run.acted_last.as_ref(),
        Turn::Running(_) => None,
    }
}

/// Returns the kind that `ended` ran as, where the program knows it.
fn ran_as(run: &Run, ended: &Ended) -> Option<Kind> {
    match run
        .sessions
        .get(&ended.session)
        .map(|session| &session.kind)
    {
        Some(Open::Known(kind)) => Some(*kind),
        Some(Open::Unknown(_)) | None => None,
    }
}

/// Returns the number of the turn after the card's last.
const fn next_turn(turn: &Turn) -> TurnNumber {
    match turn {
        Turn::Settled(Some(ended)) => ended.turn.next(),
        Turn::Settled(None) => TurnNumber::FIRST,
        Turn::Running(running) => running.turn.next(),
    }
}
