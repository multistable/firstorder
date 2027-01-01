// SPDX-License-Identifier: Apache-2.0
//! An agent's moves: the eleven rows that open a move to a turn, each with the types it is for and the condition it needs, and the order in which the others are refused.

use wire::board::{CheckState, Holder, Role};
use wire::{Code, Open, Time};

use super::{accepted_work, awaits_yes};

/// What the agent's table reads of the card, the turn and the round robin when it judges a move.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentFacts {
    /// Whether the card's work waits for a person's yes, as its type says.
    pub gate: Gate,
    /// Whether the turn's attempt still runs.
    pub attempt: Attempt,
    /// Who holds the card.
    pub holder: Open<Holder>,
    /// The revision of the card's brief. Absent where it has none.
    pub brief: Option<std::num::NonZeroU32>,
    /// The state of the card's check `signoff`, which is its sign-off. Absent where the card has none.
    pub signoff: Option<Open<CheckState>>,
    /// When the card entered done or dropped. Absent while it is open.
    pub closed_at: Option<Time>,
    /// How many whole days after its close the board lets a card be taken back into work.
    pub reopen_within_days: u32,
}

/// Whether a card's work waits for a person's yes, as its type says: the board's word for the type, or a tag's that gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// It waits: a bug or a feature, on our install.
    Gated,
    /// It does not: a question, on our install.
    Ungated,
    /// The card has no type that the board knows, so no row that names types opens a move to it.
    Untyped,
}

/// Whether a turn's attempt still runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attempt {
    /// It runs.
    Live,
    /// It ended, or a later attempt replaced it.
    Ended,
}

/// What a row of the agent's table needs of the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// A brief is on the card.
    Briefed,
    /// The card's check `signoff`, where it has one, stands settled.
    NoSignoffOpen,
    /// The card closed within the board's reopen window.
    Reopenable,
}

/// A row of the agent's table: one move that it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentRow {
    /// The role that the card leaves.
    pub from: Role,
    /// The role that it enters.
    pub to: Role,
    /// The cards that the row is for, by their gate. Absent where it is for every card.
    pub only: Option<Gate>,
    /// What the row needs of the card. Absent where it needs nothing.
    pub needs: Option<Condition>,
}

/// The agent's table: the eleven moves that it opens to a turn. Its two into done are refused besides while a comment on the card is held, which no row says: `held`, beside the other rules of held words, judges that once the table opened the move.
pub const AGENT_MOVES: [AgentRow; 11] = [
    row(
        Role::Intake,
        Role::WaitingForYes,
        Some(Gate::Gated),
        Some(Condition::Briefed),
    ),
    row(Role::Intake, Role::Working, Some(Gate::Ungated), None),
    row(Role::WaitingToStart, Role::Working, None, None),
    row(Role::Working, Role::NeedsPerson, None, None),
    row(Role::NeedsPerson, Role::Working, None, None),
    row(Role::AwaitingSignoff, Role::Working, None, None),
    row(
        Role::Working,
        Role::Landing,
        Some(Gate::Gated),
        Some(Condition::NoSignoffOpen),
    ),
    row(Role::Landing, Role::Working, None, None),
    row(Role::Done, Role::Working, None, Some(Condition::Reopenable)),
    row(Role::Working, Role::Done, Some(Gate::Ungated), None),
    row(Role::NeedsPerson, Role::Done, Some(Gate::Ungated), None),
];

/// Returns a row of the agent's table.
const fn row(from: Role, to: Role, only: Option<Gate>, needs: Option<Condition>) -> AgentRow {
    AgentRow {
        from,
        to,
        only,
        needs,
    }
}

/// The seconds of one day, by which the reopen window is counted.
const DAY: i64 = 86_400;

/// Judges a turn's move of a card from `from` to `to` at `now`.
///
/// The first refusal wins, in this order: the attempt has ended; a person took the card; the row's own condition; then the board's reason for a move that no row opens.
///
/// # Errors
///
/// Returns the code of the first refusal that holds.
pub fn judge_agent_move(from: Role, to: Role, facts: &AgentFacts, now: Time) -> Result<(), Code> {
    if facts.attempt == Attempt::Ended {
        return Err(Code::NotLive);
    }
    if super::person_holds(&facts.holder) {
        return Err(Code::Taken);
    }
    let row = AGENT_MOVES.iter().find(|row| {
        row.from == from && row.to == to && row.only.is_none_or(|only| only == facts.gate)
    });
    let Some(row) = row else {
        return Err(off_table(from, to));
    };
    match row.needs {
        Some(condition) if !holds(condition, facts, now) => Err(unmet(condition)),
        Some(_) | None => Ok(()),
    }
}

/// Judges a turn's move from `from` into every other role, in the board's order.
#[must_use]
pub fn agent_choices(from: Role, facts: &AgentFacts, now: Time) -> Vec<(Role, Result<(), Code>)> {
    super::ROLES
        .into_iter()
        .filter(|to| *to != from)
        .map(|to| (to, judge_agent_move(from, to, facts, now)))
        .collect()
}

/// Returns whether `condition` holds of the card at `now`.
fn holds(condition: Condition, facts: &AgentFacts, now: Time) -> bool {
    match condition {
        Condition::Briefed => facts.brief.is_some(),
        Condition::NoSignoffOpen => facts.signoff.as_ref().is_none_or(settled),
        Condition::Reopenable => facts.closed_at.is_some_and(|closed| {
            now.seconds_since(closed) <= i64::from(facts.reopen_within_days) * DAY
        }),
    }
}

/// Returns whether a sign-off in `state` stands settled: passed, waived or not needed. One pending, failed or rejected stands open, and so does one in a state that a newer program wrote, which this one cannot say is settled.
pub(crate) const fn settled(state: &Open<CheckState>) -> bool {
    match state {
        Open::Known(CheckState::Passed | CheckState::Waived | CheckState::NotNeeded) => true,
        Open::Known(CheckState::Pending | CheckState::Failed | CheckState::Rejected)
        | Open::Unknown(_) => false,
    }
}

/// Returns the code of a row's condition that does not hold.
const fn unmet(condition: Condition) -> Code {
    match condition {
        Condition::Briefed => Code::NoBrief,
        Condition::NoSignoffOpen => Code::PersonSignoff,
        Condition::Reopenable => Code::ReopenWindow,
    }
}

/// Returns the board's reason for a move that no row opens to an agent.
fn off_table(from: Role, to: Role) -> Code {
    if from == Role::AwaitingSignoff && to == Role::Landing {
        return Code::PersonSignoff;
    }
    match to {
        Role::Intake | Role::WaitingForYes | Role::Dropped => Code::PersonColumn,
        Role::WaitingToStart => Code::PersonAcceptance,
        Role::AwaitingSignoff | Role::Done => Code::PlatformColumn,
        Role::Working | Role::NeedsPerson | Role::Landing => {
            if awaits_yes(from) && accepted_work(to) {
                Code::BeforeAcceptance
            } else {
                Code::NoSuchMove
            }
        }
    }
}
