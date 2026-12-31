// SPDX-License-Identifier: Apache-2.0
//! Why a card waits: its state (of a card), its station (of a card), what in the policy decides it, and since when. It is told from the card's judgement, by the functions that the engine asks, on what the engine would read at the same moment, so that no second rule says what the engine does next.

use wire::access::Kind;
use wire::board::{Addressee, Role};
use wire::flow::{AttemptRef, Occasion, Since, Station};
use wire::{Open, Time};

use super::marks::{Mark, Marked};
use super::{
    AgentState, AskedOf, CardState, Detail, Gate, HandedOnFor, Logged, PoolHeard, Reason,
    Situation, Unlogged,
};
use crate::attempt::{Attempt, KeptAttempt};
use crate::begin::unread;
use crate::run::Follow;
use crate::step::{JudgedStep, Judgement, Step, judge, judge_step};
use crate::turn::{Running, Turn};

/// The id of the tag that pauses a card, by which its state (of a card) is told apart from that of another tag that holds turns.
const PAUSED: &str = "paused";

/// The id of the tag that sets a card apart for a person to look at, told apart as [`PAUSED`] is.
const QUARANTINED: &str = "quarantined";

/// What is known of a card at one moment, from which it is told why the card waits.
#[derive(Clone, Copy, Debug)]
pub struct Known<'a> {
    /// What its log says of it.
    pub logged: &'a Logged,
    /// Its situation, as a step reads it.
    pub situation: &'a Situation,
    /// What else of its board's reading is told of it.
    pub detail: &'a Detail,
    /// What the store (of the flow) alone knows of it.
    pub unlogged: &'a Unlogged,
    /// The moment.
    pub now: Time,
}

/// Why a card waits, or that it waits for nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Why {
    /// What holds of it.
    pub state: CardState,
    /// Which part of a card's way it is in. None of a closed card, and where a newer program wrote the role of its column.
    pub station: Option<Station>,
    /// The id of the policy's tag, or the name of its type of card, that decides it. None where the policy decides nothing of it.
    pub rule: Option<String>,
    /// Since when it holds.
    pub since: Since,
}

/// Why nothing is told of a card: no sentence says what holds of it, and none is guessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Untold {
    /// A newer program wrote the role of its column, its holder, or whom its ask is for.
    Newer,
    /// No one holds it: neither the program nor a person.
    NoOneHolds,
    /// It is open, in a column whose role closes a card.
    OpenThoughDone,
    /// Its organisation is paused, which holds back its turn.
    OrganisationPaused,
    /// Its log says that a turn is going, and the store keeps no such attempt, or keeps it with no pool.
    AtOdds,
}

impl Untold {
    /// Returns what holds of the card, for whoever mends the program.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Newer => "a newer program wrote what holds of it",
            Self::NoOneHolds => "no one holds it",
            Self::OpenThoughDone => "it is open, in a column that closes a card",
            Self::OrganisationPaused => "its organisation is paused",
            Self::AtOdds => "its log and the store disagree on its attempt",
        }
    }
}

/// Returns why the card that is `known` waits. A closed card that owes nothing is told so first; then that no engine has the lease (of the engine), and then that the program's step of the card fails, since neither waits for a person, whatever the card's own judgement says; and then what that judgement says.
///
/// # Errors
///
/// Returns what holds of the card where no sentence says it.
pub fn why(known: &Known<'_>) -> Result<Why, Untold> {
    let judged = judge(&known.logged.run, known.situation, known.now);
    let (state, since) = if judged.step == Step::Retire {
        (CardState::Closed, known.since(&judged))
    } else if let Some(since) = known.stood_still() {
        (CardState::StoodStill, since)
    } else if let Some(failing) = known.unlogged.failing_since {
        (CardState::Late, only(failing))
    } else {
        known.stepped(&judged)?
    };
    Ok(Why {
        station: known.station(),
        rule: known.rule(&state),
        state,
        since,
    })
}

/// Returns that something holds since `at`, which no line (of the log) says.
const fn only(at: Time) -> Since {
    Since { at, line: None }
}

impl<'a> Known<'a> {
    /// Returns since when no engine has the lease (of the engine), or none where one has it. Where none ever had it, that is since the card's first line (of the log).
    fn stood_still(&self) -> Option<Since> {
        match self.unlogged.leased_until {
            Some(until) if until > self.now => None,
            Some(until) => Some(only(until)),
            None => Some(self.logged.marks.since(&[]).into()),
        }
    }

    /// Returns the state (of a card) that `judged`, its judgement, comes to, by what the store keeps of its attempts, and since when.
    fn stepped(&self, judged: &Judgement) -> Result<(CardState, Since), Untold> {
        let run = &self.logged.run;
        let since = self.since(judged);
        let of = |state: AgentState| Ok((CardState::Agent(state), since));
        match judge_step(judged.step, run, &self.unlogged.kept, self.now) {
            JudgedStep::AttemptStands => Ok((
                CardState::Agent(AgentState::LastNotGone),
                self.logged.marks.since(&[Marked::TurnEnded]).into(),
            )),
            JudgedStep::NextUnoffered { until: _ } => match self.pool()? {
                Some(_) => of(AgentState::AnotherCalled),
                None => of(AgentState::NowhereToRun),
            },
            // The attempt of a turn that ended at its limit may lapse too: no other is called for it.
            JudgedStep::Lapsed { attempt, until: _ } if judged.reason == Reason::TurnGoing => {
                self.quiet(attempt)
            }
            JudgedStep::Lapsed {
                attempt: _,
                until: _,
            } => self.waits(judged.reason, since),
            JudgedStep::Taken(step) => match step {
                Step::Retire => Ok((CardState::Closed, since)),
                Step::Begin(begin) => match self.pool()? {
                    None => of(AgentState::NowhereToRun),
                    Some(_) => match begin.occasion {
                        Occasion::Declined => Ok((CardState::DeclineUntold, since)),
                        Occasion::First | Occasion::Reopened | Occasion::News => {
                            of(AgentState::Calling)
                        }
                    },
                },
                Step::Stop {
                    turn: _,
                    attempt: _,
                } => of(AgentState::Stopping),
                Step::End {
                    turn: _,
                    attempt: _,
                }
                | Step::HandOn { turn: _ }
                | Step::Move { to: _, why: _ } => Ok((CardState::NextStepOwed, since)),
                Step::Wait { until: _ } => self.waits(judged.reason, since),
            },
        }
    }

    /// Returns the state (of a card) of one whose step is to wait, for `reason`, and since when, which `since` says where nothing nearer does.
    fn waits(&self, reason: Reason, since: Since) -> Result<(CardState, Since), Untold> {
        let state = match reason {
            Reason::TurnGoing => return self.running(since),
            Reason::NothingNew => return self.settled(since),
            Reason::TurnStopping => CardState::Agent(AgentState::Stopping),
            Reason::NewsGathers => CardState::Agent(AgentState::Gathering),
            Reason::HeldByAPerson => CardState::Taken,
            Reason::HeldByNobody => {
                return Err(match &self.situation.holder {
                    Open::Known(_) => Untold::NoOneHolds,
                    Open::Unknown(_) => Untold::Newer,
                });
            }
            Reason::RoleGivesNoTurn => {
                return Err(match &self.situation.role {
                    Open::Known(_) => Untold::OpenThoughDone,
                    Open::Unknown(_) => Untold::Newer,
                });
            }
            Reason::TurnsHeld => match self.situation.turns_held_by.first() {
                Some(tag) if tag.as_str() == PAUSED => CardState::Paused,
                Some(tag) if tag.as_str() == QUARANTINED => CardState::Quarantined,
                Some(tag) => CardState::HeldByTag(tag.clone()),
                None => return Err(Untold::AtOdds),
            },
            Reason::NoYes => CardState::NoYes,
            Reason::NeedsAPerson => CardState::PutToAPerson,
            Reason::AwaitsSignoff => CardState::AwaitsSignoff,
            // Each of these comes with a step of its own, which is no wait.
            Reason::LimitReached
            | Reason::Closed
            | Reason::TurnClaimed
            | Reason::HandOnOwed
            | Reason::MoveOwed
            | Reason::TurnOwed => CardState::NextStepOwed,
        };
        Ok((state, since))
    }

    /// Returns the state (of a card) of one whose turn is going, by where its attempt is as the store keeps it: a claim that the engine has not taken yet is one already, since its agent starts.
    fn running(&self, since: Since) -> Result<(CardState, Since), Untold> {
        let kept = self.kept().ok_or(Untold::AtOdds)?;
        let of = |state: AgentState, since| Ok((CardState::Agent(state), since));
        match kept.is {
            Attempt::Offered => {
                let pool = self.pool()?.ok_or(Untold::AtOdds)?;
                if !self.has_room(pool) {
                    of(AgentState::NoRoom, since)
                } else if pool.offline(self.now) {
                    let quiet = pool.heard.or(self.unlogged.offered);
                    of(AgentState::Offline, quiet.map_or(since, only))
                } else {
                    of(AgentState::InLine, since)
                }
            }
            Attempt::Claimed | Attempt::Started => {
                let claimed = self.logged.marks.last(&Marked::AttemptClaimed);
                let of_this = claimed
                    .map(Since::from)
                    .filter(|line| line.line > since.line);
                let heard = kept.heard.map_or(since, only);
                of(AgentState::AtWork, of_this.unwrap_or(heard))
            }
            Attempt::Leaving => match kept.stopped {
                Some(stopped) => of(AgentState::Stopping, only(stopped)),
                None => self.quiet(kept.attempt),
            },
        }
    }

    /// Returns that nothing was heard of `attempt` for as long as a claim lasts, since it was last heard of.
    fn quiet(&self, attempt: AttemptRef) -> Result<(CardState, Since), Untold> {
        let kept = self.unlogged.kept.iter();
        let heard = kept
            .filter(|kept| kept.attempt == attempt)
            .find_map(|kept| kept.heard)
            .ok_or(Untold::AtOdds)?;
        Ok((CardState::Agent(AgentState::GoneQuiet), only(heard)))
    }

    /// Returns the state (of a card) of one that nothing owes a turn: what it asks a person, whom it was handed on to, or what its role waits for, and since when, which `since` says where nothing nearer does.
    fn settled(&self, since: Since) -> Result<(CardState, Since), Untold> {
        let marks = &self.logged.marks;
        let first_ask =
            (self.detail.asks.iter()).min_by_key(|(ask, _)| marks.last(&Marked::Asked(*ask)));
        if let Some((ask, to)) = first_ask {
            let whom = match to {
                Open::Known(Addressee::Engineer) => AskedOf::Engineer,
                Open::Known(Addressee::Reporter) => AskedOf::Reporter,
                Open::Known(Addressee::Everyone | Addressee::DuplicateReporters) => AskedOf::Anyone,
                Open::Unknown(_) => return Err(Untold::Newer),
            };
            let put = marks.since(&[Marked::Asked(*ask)]);
            return Ok((CardState::Asked(whom), put.into()));
        }
        if let Some(on) = self.handed_on() {
            let handed = marks.since(&[Marked::HandedOn]);
            return Ok((CardState::HandedOn(on), handed.into()));
        }
        let moved = marks.last(&Marked::Moved).map(Since::from);
        match &self.situation.role {
            Open::Known(Role::Intake | Role::WaitingForYes) => match self.situation.gate {
                Gate::Gated | Gate::Untyped => match &self.detail.barred_by {
                    Some(tag) => {
                        let tagged = marks.since(&[Marked::Tagged(tag.clone())]);
                        Ok((CardState::NobodyAccepts(tag.clone()), tagged.into()))
                    }
                    None => Ok((CardState::AwaitsYes, moved.unwrap_or(since))),
                },
                Gate::Ungated => Ok((CardState::NothingNew, since)),
            },
            Open::Known(Role::Landing) => Ok((CardState::Landing, moved.unwrap_or(since))),
            // The last three give their cards a reason of their own, or none is told of them.
            Open::Known(
                Role::WaitingToStart
                | Role::Working
                | Role::NeedsPerson
                | Role::AwaitingSignoff
                | Role::Done
                | Role::Dropped,
            ) => Ok((CardState::NothingNew, since)),
            Open::Unknown(_) => Err(Untold::Newer),
        }
    }

    /// Returns what the card was handed on for, where it was, since its last turn ended.
    fn handed_on(&self) -> Option<HandedOnFor> {
        let run = &self.logged.run;
        match &run.turn {
            Turn::Settled(Some(ended)) if run.handed_on => HandedOnFor::of(&ended.how),
            Turn::Settled(_) | Turn::Running(_) => None,
        }
    }

    /// Returns the pool that the card's offer (of an attempt) goes to, or none where the organisation has none.
    ///
    /// # Errors
    ///
    /// Returns that the organisation is paused, where it is: no offer (of an attempt) is then made or claimed.
    fn pool(&self) -> Result<Option<&'a PoolHeard>, Untold> {
        match self.unlogged.paused_since {
            Some(_) => Err(Untold::OrganisationPaused),
            None => Ok(self.unlogged.pool.as_ref()),
        }
    }

    /// Returns the turn that runs, where one does.
    fn turn(&self) -> Option<&'a Running> {
        match &self.logged.run.turn {
            Turn::Running(running) => Some(running),
            Turn::Settled(_) => None,
        }
    }

    /// Returns the attempt that runs, as the store keeps it.
    fn kept(&self) -> Option<&'a KeptAttempt> {
        let running = self.turn()?;
        (self.unlogged.kept.iter()).find(|kept| {
            kept.attempt.turn == running.turn && kept.attempt.attempt == running.attempt
        })
    }

    /// Returns the kind that the turn that runs has, where the program knows it.
    fn kind_at_work(&self) -> Option<Kind> {
        let session = self.logged.run.sessions.get(&self.turn()?.session)?;
        match session.kind {
            Open::Known(kind) => Some(kind),
            Open::Unknown(_) => None,
        }
    }

    /// Returns whether `pool` has a slot, taken or not, of the kind of the turn that runs. A kind that the program does not know has none anywhere.
    fn has_room(&self, pool: &PoolHeard) -> bool {
        self.kind_at_work().is_some_and(|kind| {
            let slots = pool.slots.by_kind();
            slots.iter().any(|(of, slots)| *of == kind && *slots > 0)
        })
    }

    /// Returns the card's station: the kind of its agent while one has it, claimed and not known to be gone, else what the role of its column says. A card in working, or that needs a person, is where the kind of its last session is.
    fn station(&self) -> Option<Station> {
        if self.situation.closed {
            return None;
        }
        let of_kind = |kind| match kind {
            Kind::Build => Station::Build,
            Kind::Investigate => Station::Investigate,
        };
        let has_it = self.kept().is_some_and(|kept| match kept.is {
            Attempt::Claimed | Attempt::Started | Attempt::Leaving => true,
            Attempt::Offered => false,
        });
        if let Some(kind) = self.kind_at_work().filter(|_| has_it) {
            return Some(of_kind(kind));
        }
        match &self.situation.role {
            Open::Known(Role::Intake | Role::WaitingForYes) => Some(Station::Intake),
            Open::Known(Role::WaitingToStart) => Some(Station::Queue),
            Open::Known(Role::Working | Role::NeedsPerson) => {
                let last = self.logged.run.sessions.last_key_value();
                let kind = last.map(|(_, session)| &session.kind);
                Some(match kind {
                    Some(Open::Known(kind)) => of_kind(*kind),
                    Some(Open::Unknown(_)) | None => Station::Build,
                })
            }
            Open::Known(Role::AwaitingSignoff) => Some(Station::Verify),
            Open::Known(Role::Landing) => Some(Station::Land),
            Open::Known(Role::Done | Role::Dropped) | Open::Unknown(_) => None,
        }
    }

    /// Returns what in the policy decides `state`: the tag that holds the card's turns or bars its yes, or the type that asks a yes, where the policy knows the card's.
    fn rule(&self, state: &CardState) -> Option<String> {
        match state {
            CardState::Paused => Some(PAUSED.to_owned()),
            CardState::Quarantined => Some(QUARANTINED.to_owned()),
            CardState::HeldByTag(tag) | CardState::NobodyAccepts(tag) => Some(tag.to_string()),
            CardState::AwaitsYes => match self.situation.gate {
                Gate::Gated => self.detail.card_type.as_ref().map(ToString::to_string),
                Gate::Untyped | Gate::Ungated => None,
            },
            CardState::Agent(_)
            | CardState::Taken
            | CardState::DeclineUntold
            | CardState::NoYes
            | CardState::PutToAPerson
            | CardState::Asked(_)
            | CardState::HandedOn(_)
            | CardState::NothingNew
            | CardState::AwaitsSignoff
            | CardState::Landing
            | CardState::Late
            | CardState::StoodStill
            | CardState::NextStepOwed
            | CardState::Closed => None,
        }
    }

    /// Returns since when the card is as `judged` says: the line (of the log) that its reason rests on, or, of a turn past its limit (of a turn), that limit, which no line says.
    fn since(&self, judged: &Judgement) -> Since {
        let last = |what: &[Marked]| self.logged.marks.since(what).into();
        match judged.reason {
            Reason::LimitReached => {
                let limit = self.turn().and_then(Running::limit);
                limit.map_or_else(|| last(&[Marked::TurnStarted]), only)
            }
            Reason::Closed => last(&[Marked::Closed, Marked::Moved]),
            Reason::HeldByAPerson => last(&[Marked::Taken]),
            Reason::TurnsHeld => match self.situation.turns_held_by.first() {
                Some(tag) => last(&[Marked::Tagged(tag.clone())]),
                None => last(&[Marked::Moved]),
            },
            Reason::TurnClaimed => last(&[Marked::AttemptClaimed]),
            Reason::TurnGoing => last(&[Marked::TurnStarted, Marked::AttemptLost]),
            Reason::TurnStopping => last(&[Marked::TurnStopping]),
            Reason::HandOnOwed | Reason::NothingNew => last(&[Marked::TurnEnded]),
            Reason::MoveOwed => last(&[self.called_for(judged.step)]),
            Reason::TurnOwed | Reason::NewsGathers => match judged.step {
                Step::Begin(begin) => self.owed_by(begin.occasion).into(),
                Step::Stop {
                    turn: _,
                    attempt: _,
                }
                | Step::End {
                    turn: _,
                    attempt: _,
                }
                | Step::HandOn { turn: _ }
                | Step::Move { to: _, why: _ }
                | Step::Wait { until: _ }
                | Step::Retire => self.news().into(),
            },
            Reason::HeldByNobody
            | Reason::NoYes
            | Reason::NeedsAPerson
            | Reason::AwaitsSignoff
            | Reason::RoleGivesNoTurn => last(&[Marked::Moved]),
        }
    }

    /// Returns which of its lines (of the log) call for the platform's move `step`: a decision's, or a pull's.
    fn called_for(&self, step: Step) -> Marked {
        let decided = self.logged.run.follows.decided().map(Follow::why);
        match step {
            Step::Move { to: _, why } if decided == Some(why) => Marked::Decided,
            Step::Move { to: _, why: _ }
            | Step::Begin(_)
            | Step::Stop {
                turn: _,
                attempt: _,
            }
            | Step::End {
                turn: _,
                attempt: _,
            }
            | Step::HandOn { turn: _ }
            | Step::Wait { until: _ }
            | Step::Retire => Marked::Pulled,
        }
    }

    /// Returns the first line (of the log) of news that the card's session has not read, else the end of its last turn.
    fn news(&self) -> Mark {
        unread(&self.logged.run, self.situation).map_or_else(
            || self.logged.marks.since(&[Marked::TurnEnded]),
            |wake| Mark {
                seq: wake.seq,
                at: wake.at,
            },
        )
    }

    /// Returns the line (of the log) that owes the card a turn for `occasion`: the no, the move or the opening again that calls for it, or, where the last turn ended later, that end, which owes a stopped turn again; or the first news that its session has not read.
    fn owed_by(&self, occasion: Occasion) -> Mark {
        let marks = &self.logged.marks;
        match occasion {
            Occasion::Declined => marks.since(&[Marked::Declined]),
            Occasion::First => marks.since(&[Marked::Moved, Marked::TurnEnded]),
            Occasion::Reopened => marks.since(&[Marked::Reopened, Marked::TurnEnded]),
            Occasion::News => self.news(),
        }
    }
}
