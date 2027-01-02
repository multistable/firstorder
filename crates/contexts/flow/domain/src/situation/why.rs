// SPDX-License-Identifier: Apache-2.0
//! Why a card waits: its state (of a card), its station (of a card), what in the policy decides it, and since when. It is told from the card's judgement, by the functions that the engine asks, on what the engine would read at the same moment, so that no second rule says what the engine does next.

mod since;

use std::slice;

use wire::access::Kind;
use wire::board::{Addressee, Role, TagId};
use wire::flow::{Occasion, Since, Station};
use wire::policy::PAUSED;
use wire::{Open, Time};

use super::marks::Marked;
use super::{
    AfterSignoff, AgentState, AskedOf, CardState, Decided, Detail, Gate, HandedOnFor, Logged,
    PoolHeard, Reason, Situation, Unlogged,
};
use crate::attempt::{Attempt, KeptAttempt};
use crate::begin::untold;
use crate::pool::{lapses_at, silent};
use crate::run::Follow;
use crate::step::{JudgedStep, Judgement, Step, judge, judge_step};
use crate::turn::{Running, Turn};
use since::Place;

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
    pub key: Option<String>,
    /// Since when it holds.
    pub since: Since,
}

/// Why nothing is told of a card: no sentence says what holds of it, and none is guessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaid {
    /// A newer program wrote the role of its column, its holder, or whom its ask is for.
    Newer,
    /// No one holds it: neither the program nor a person.
    NoOneHolds,
    /// It is open, in a column whose role closes a card.
    OpenThoughDone,
    /// Its log says that a turn is going, and the store keeps no such attempt, or keeps it with no pool.
    AtOdds,
}

impl Unsaid {
    /// Returns what holds of the card, for whoever mends the program.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Newer => "a newer program wrote what holds of it",
            Self::NoOneHolds => "no one holds it",
            Self::OpenThoughDone => "it is open, in a column that closes a card",
            Self::AtOdds => "its log and the store disagree on its attempt",
        }
    }
}

/// Returns why the card that is `known` waits. A closed card that owes nothing is told so first, but one that a person holds while its reporter is still to be told of its decline; then that no engine has the lease (of the engine), and then that the program's step of the card fails, since neither waits for a person, whatever the card's own judgement says; and then what that judgement says.
///
/// # Errors
///
/// Returns what holds of the card where no sentence says it.
pub fn why(known: &Known<'_>) -> Result<Why, Unsaid> {
    let judged = known.judged();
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
        key: known.key(&state),
        state,
        since,
    })
}

/// Returns that something holds since `at`, which no line (of the log) says.
const fn only(at: Time) -> Since {
    Since { at, line: None }
}

impl<'a> Known<'a> {
    /// Returns the card's judgement, as it is told: the engine's own, but of a closed card that a person holds while its reporter is still to be told of its decline. The engine retires that one, since it owes nothing until it is handed back, and what is told of it is what keeps the telling back: that a person holds it.
    fn judged(&self) -> Judgement {
        let (run, situation) = (&self.logged.run, self.situation);
        let judged = judge(run, situation, self.now);
        let taken = situation.held_by_another() == Some(Reason::HeldByAPerson);
        if judged.step == Step::Retire && taken && untold(run, situation).is_some() {
            return Judgement {
                step: Step::Wait { until: None },
                reason: Reason::HeldByAPerson,
            };
        }
        judged
    }

    /// Returns since when no engine has the lease (of the engine), or none where one has it. Where none ever had it, that is since the card's first line (of the log).
    fn stood_still(&self) -> Option<Since> {
        match self.unlogged.leased_until {
            Some(until) if until > self.now => None,
            Some(until) => Some(only(until)),
            None => Some(self.logged.marks.since(&[]).into()),
        }
    }

    /// Returns the state (of a card) that `judged`, its judgement, comes to, by what the store keeps of its attempts, and since when.
    fn stepped(&self, judged: &Judgement) -> Result<(CardState, Since), Unsaid> {
        let run = &self.logged.run;
        let since = self.since(judged);
        let of = |state: AgentState| Ok((CardState::Agent(state), since));
        match judge_step(judged.step, run, &self.unlogged.kept, self.now) {
            JudgedStep::AttemptStands => Ok(self.unless_offline(AgentState::LastNotGone, since)),
            JudgedStep::NextUnoffered { until: _ } => match self.unlogged.pool {
                Some(_) => of(AgentState::AnotherCalled),
                None => of(AgentState::NowhereToRun),
            },
            // The attempt of a turn that ended at its limit may lapse too: no other is called for
            // it, so the lapse is told where a turn is going, and nowhere else.
            JudgedStep::Lapsed {
                attempt: _,
                until: _,
            } => self.waits(judged.reason, since),
            JudgedStep::Taken(step) => match step {
                Step::Retire => Ok((CardState::Closed, since)),
                // The pause is asked first, as where the engine begins a turn: no offer (of an
                // attempt) is made while it stands, whatever pool there is.
                Step::Begin(begin) => match (self.unlogged.paused_since, self.unlogged.pool) {
                    (Some(paused), _) => {
                        let later = if paused.line > since.line {
                            paused
                        } else {
                            since
                        };
                        Ok((CardState::OrganisationPaused, later))
                    }
                    (None, None) => of(AgentState::NowhereToRun),
                    // No agent is called for it: the program says that the consult goes unanswered.
                    (None, Some(pool)) if begin.finds_no_slot(pool.slots) => {
                        Ok((CardState::NextStepOwed, since))
                    }
                    (None, Some(_)) => match begin.occasion {
                        Occasion::Declined => Ok((CardState::DeclineUntold, since)),
                        Occasion::First
                        | Occasion::Reopened
                        | Occasion::News
                        | Occasion::Consulted
                        | Occasion::Unanswered => of(AgentState::Calling),
                    },
                },
                Step::Stop {
                    turn: _,
                    attempt: _,
                    cause: _,
                } => Ok(self.stopping(since)),
                Step::End {
                    turn: _,
                    attempt: _,
                }
                | Step::Unanswered { consult: _ }
                | Step::HandOn { turn: _ }
                | Step::Move { to: _, why: _ } => Ok((CardState::NextStepOwed, since)),
                Step::Wait { until: _ } => self.waits(judged.reason, since),
            },
        }
    }

    /// Returns the state (of a card) of one whose step is to wait, for `reason`, and since when, which `since` says where nothing nearer does.
    fn waits(&self, reason: Reason, since: Since) -> Result<(CardState, Since), Unsaid> {
        let state = match reason {
            Reason::TurnGoing => return self.running(since),
            Reason::NothingNew => return self.settled(since),
            Reason::TurnStopping => return Ok(self.stopping(since)),
            Reason::NewsGathers => CardState::Agent(AgentState::Gathering),
            Reason::HeldByAPerson => return Ok(self.held_by_a_person(since)),
            Reason::HeldByNobody => {
                return Err(match &self.situation.holder {
                    Open::Known(_) => Unsaid::NoOneHolds,
                    Open::Unknown(_) => Unsaid::Newer,
                });
            }
            Reason::RoleGivesNoTurn => {
                return Err(match &self.situation.role {
                    Open::Known(_) => Unsaid::OpenThoughDone,
                    Open::Unknown(_) => Unsaid::Newer,
                });
            }
            Reason::TurnsHeld => match self.hold() {
                Some(tag) if tag.as_str() == PAUSED => CardState::Paused,
                Some(tag) => CardState::HeldByTag(tag.clone()),
                None => return Err(Unsaid::AtOdds),
            },
            Reason::NoYes => CardState::NoYes,
            Reason::NeedsAPerson => CardState::PutToAPerson,
            Reason::AwaitsSignoff => CardState::AwaitsSignoff(AfterSignoff::Move),
            // Each of these comes with a step of its own, which is no wait.
            Reason::LimitReached
            | Reason::Closed
            | Reason::OrganisationPaused
            | Reason::TurnClaimed
            | Reason::NoAnswer
            | Reason::HandOnOwed
            | Reason::MoveOwed
            | Reason::TurnOwed => CardState::NextStepOwed,
        };
        Ok((state, since))
    }

    /// Returns the state (of a card) of one that a person holds: that they took it over, and `since`; or that it awaits its sign-off, where it is open, the sign-off is too, and a last merge still owes it its end, since that merge, or its taking where that came later. In a role that the program does not know, the board offers no end that the sign-off would bring, so that the card is told as theirs.
    fn held_by_a_person(&self, since: Since) -> (CardState, Since) {
        let card = self.situation;
        let known = match &card.role {
            Open::Known(_) => true,
            Open::Unknown(_) => false,
        };
        let merged = self.logged.run.follows.pulled() == Some(Follow::LastMerged);
        if merged && known && card.signoff_open && !card.closed {
            let marks = &self.logged.marks;
            let merge = marks.since(&[Marked::Pulled, Marked::Taken]);
            let merge = self.so_since(merge, &Place::Person);
            (CardState::AwaitsSignoff(AfterSignoff::Done), merge.into())
        } else {
            (CardState::Taken, since)
        }
    }

    /// Returns the tag that is told of those that hold the card's turns: `paused` first, whose sentence says until when no agent works on the card and stays true while another tag holds it too; and else the first by its id, whose sentence says that one can work on it again once that tag is off.
    fn hold(&self) -> Option<&'a TagId> {
        let holds = &self.situation.turns_held_by;
        let mut ids = holds.iter();
        ids.find(|tag| tag.as_str() == PAUSED)
            .or_else(|| holds.first())
    }

    /// Returns the state (of a card) of one whose turn is going, by where its attempt is as the store keeps it: a claim that the engine has not taken yet is one already, since its agent starts. An attempt that no stop asked to go has gone quiet once it was not heard of for as long as a claim lasts, whether or not the engine lapsed its claim yet; one that is heard of after the lapse was asked to go by it.
    fn running(&self, since: Since) -> Result<(CardState, Since), Unsaid> {
        let kept = self.kept().ok_or(Unsaid::AtOdds)?;
        let unheard = (kept.heard)
            .filter(|heard| kept.stopped.is_none() && lapses_at(*heard) <= self.now)
            .map(only);
        Ok(match (kept.is, unheard) {
            (Attempt::Offered, _) => {
                let pool = self.unlogged.pool.ok_or(Unsaid::AtOdds)?;
                if self.has_room(&pool) {
                    self.unless_offline(AgentState::InLine, since)
                } else {
                    (CardState::Agent(AgentState::NoRoom), since)
                }
            }
            (Attempt::Claimed | Attempt::Started | Attempt::Leaving, Some(heard)) => {
                self.unless_offline(AgentState::GoneQuiet, heard)
            }
            (Attempt::Claimed | Attempt::Started, None) => {
                let claimed = self.logged.marks.last(&Marked::AttemptClaimed);
                let of_this = claimed
                    .map(Since::from)
                    .filter(|line| line.line > since.line);
                let heard = kept.heard.map_or(since, only);
                let since = of_this.unwrap_or(heard);
                (CardState::Agent(AgentState::AtWork), since)
            }
            (Attempt::Leaving, None) => {
                let asked = kept.stopped.or(self.unlogged.lapsed);
                self.unless_offline(AgentState::Stopping, asked.map_or(since, only))
            }
        })
    }

    /// Returns that the turn that runs has to stop, and `since`; or, where an agent has it, that the agent's pool is offline, where it is.
    fn stopping(&self, since: Since) -> (CardState, Since) {
        if self.an_agent_has_it() {
            self.unless_offline(AgentState::Stopping, since)
        } else {
            (CardState::Agent(AgentState::Stopping), since)
        }
    }

    /// Returns `state` and `since`, where the card waits for its attempt to be claimed or to be gone; or, where the attempt's pool is offline, that it is, since it was last heard of: an admin has to look at it. No pool claims an offer (of an attempt) before it calls again. That an attempt is gone is shown by a call of its pool too, which does not name it, by a return by its runner (of a pool), or by the word of what ran it that it ended, so one that somebody heard of within the time after which a runner is silent is not told so, whoever heard of it. Whether the organisation is paused is not asked, since a pause keeps no pool from calling.
    fn unless_offline(&self, state: AgentState, since: Since) -> (CardState, Since) {
        let heard = |kept: &KeptAttempt| kept.heard.is_some_and(|heard| !silent(heard, self.now));
        let just_heard = self.unlogged.kept.iter().any(heard);
        let pool = self.unlogged.pool.as_ref();
        let (state, since) = match pool.filter(|pool| !just_heard && pool.offline(self.now)) {
            Some(pool) => {
                let last = pool.heard.or(self.unlogged.offered);
                (AgentState::Offline, last.map_or(since, only))
            }
            None => (state, since),
        };
        (CardState::Agent(state), since)
    }

    /// Returns the state (of a card) of one that nothing owes a turn: what it asks a person, whom it was handed on to, or what its role waits for, and since when, which `since` says where nothing nearer does.
    fn settled(&self, since: Since) -> Result<(CardState, Since), Unsaid> {
        let marks = &self.logged.marks;
        let first_ask =
            (self.detail.asks.iter()).min_by_key(|(ask, _)| marks.last(&Marked::Asked(*ask)));
        if let Some((ask, to)) = first_ask {
            let whom = match to {
                Open::Known(Addressee::Engineer) => AskedOf::Engineer,
                Open::Known(Addressee::Reporter) => AskedOf::Reporter,
                Open::Known(Addressee::Everyone | Addressee::DuplicateReporters) => AskedOf::Anyone,
                Open::Unknown(_) => return Err(Unsaid::Newer),
            };
            let asked = Marked::Asked(*ask);
            let place = Place::Ask(marks.since(slice::from_ref(&asked)));
            return Ok((CardState::Asked(whom), self.in_its_column([asked], &place)));
        }
        if let Some(on) = self.handed_on() {
            let since = self.in_its_column([Marked::HandedOn], &Place::HandedOn);
            return Ok((CardState::HandedOn(on), since));
        }
        match &self.situation.role {
            Open::Known(Role::Intake | Role::WaitingForYes) => Ok(self.at_the_gate(since)),
            Open::Known(Role::Landing) => Ok((CardState::Landing, self.entered().into())),
            // The last three give their cards a reason of their own, or none is told of them.
            Open::Known(
                Role::WaitingToStart
                | Role::Working
                | Role::NeedsPerson
                | Role::AwaitingSignoff
                | Role::Done
                | Role::Dropped,
            ) => Ok((CardState::NothingNew, since)),
            Open::Unknown(_) => Err(Unsaid::Newer),
        }
    }

    /// Returns the state (of a card) of one that stands short of the gate and has nothing new, and since when: that it waits for its yes, since it entered its column, or that a tag says that nobody gives it one; or, where it has its yes, as one that was opened again or moved back keeps it, that it does. Where a tag says then that nobody accepts it, or its type asks no yes, nothing new has come to it, and no more is told.
    fn at_the_gate(&self, since: Since) -> (CardState, Since) {
        let barred_by = self.detail.barred_by.as_ref();
        let (state, what) = match (self.situation.gate, self.situation.decided, barred_by) {
            (Gate::Ungated, Decided::Awaited | Decided::Yes | Decided::No, _) => {
                return (CardState::NothingNew, since);
            }
            (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No, None) => {
                return (CardState::AwaitsYes, self.entered().into());
            }
            (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No, Some(tag)) => (
                CardState::NobodyAccepts(tag.clone()),
                Marked::Tagged(tag.clone()),
            ),
            (Gate::Gated | Gate::Untyped, Decided::Yes, Some(tag)) => {
                (CardState::NothingNew, Marked::Tagged(tag.clone()))
            }
            (Gate::Gated | Gate::Untyped, Decided::Yes, None) => {
                (CardState::HasItsYes, Marked::Accepted)
            }
        };
        // Of several tags that say that nobody accepts the card, the first by its id is told, so
        // that one before it kept this from being told until it was taken off.
        let bars = self.detail.bars.iter();
        let before = bars.filter(|bar| barred_by.is_none_or(|tag| *bar < tag));
        let needs = before.cloned().map(Marked::Untagged).chain([what]);
        (state, self.in_its_column(needs, &Place::Settled))
    }

    /// Returns what the card was handed on for, where it was, since its last turn ended.
    fn handed_on(&self) -> Option<HandedOnFor> {
        let run = &self.logged.run;
        match &run.turn {
            Turn::Settled(Some(ended)) if run.handed_on => HandedOnFor::of(&ended.how),
            Turn::Settled(_) | Turn::Running(_) => None,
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

    /// Returns whether an agent has the card: a pool claimed the attempt that runs, and it is not known to be gone.
    fn an_agent_has_it(&self) -> bool {
        self.kept().is_some_and(|kept| match kept.is {
            Attempt::Claimed | Attempt::Started | Attempt::Leaving => true,
            Attempt::Offered => false,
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

    /// Returns the card's station: the kind of its agent while one has it, claimed and not known to be gone, else what the role of its column says. A card in working, or that needs a person, is where the kind of its last session is, but for one in which only answering turns ran, since none of them worked on the card.
    fn station(&self) -> Option<Station> {
        if self.situation.closed {
            return None;
        }
        let of_kind = |kind| match kind {
            Kind::Build => Station::Build,
            Kind::Investigate => Station::Investigate,
        };
        if let Some(kind) = self.kind_at_work().filter(|_| self.an_agent_has_it()) {
            return Some(of_kind(kind));
        }
        match &self.situation.role {
            Open::Known(Role::Intake | Role::WaitingForYes) => Some(Station::Intake),
            Open::Known(Role::WaitingToStart) => Some(Station::Queue),
            Open::Known(Role::Working | Role::NeedsPerson) => {
                let mut sessions = self.logged.run.sessions.values().rev();
                let last = sessions.find(|session| session.last_start.is_some());
                Some(match last.map(|session| &session.kind) {
                    Some(Open::Known(kind)) => of_kind(*kind),
                    Some(Open::Unknown(_)) | None => Station::Build,
                })
            }
            Open::Known(Role::AwaitingSignoff) => Some(Station::Verify),
            Open::Known(Role::Landing) => Some(Station::Land),
            Open::Known(Role::Done | Role::Dropped) | Open::Unknown(_) => None,
        }
    }

    /// Returns the key of what in the policy decides `state`: of the tag that holds the card's turns or bars its yes, or of the type that asks a yes, where the policy knows the card's.
    fn key(&self, state: &CardState) -> Option<String> {
        match state {
            CardState::Paused => Some(PAUSED.to_owned()),
            CardState::HeldByTag(tag) | CardState::NobodyAccepts(tag) => Some(tag.to_string()),
            CardState::AwaitsYes => match self.situation.gate {
                Gate::Gated => self.detail.card_type.as_ref().map(ToString::to_string),
                Gate::Untyped | Gate::Ungated => None,
            },
            CardState::Agent(_)
            | CardState::Taken
            | CardState::OrganisationPaused
            | CardState::DeclineUntold
            | CardState::HasItsYes
            | CardState::NoYes
            | CardState::PutToAPerson
            | CardState::Asked(_)
            | CardState::HandedOn(_)
            | CardState::NothingNew
            | CardState::AwaitsSignoff(_)
            | CardState::Landing
            | CardState::Late
            | CardState::StoodStill
            | CardState::NextStepOwed
            | CardState::Closed => None,
        }
    }
}
