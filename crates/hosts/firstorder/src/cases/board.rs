// SPDX-License-Identifier: Apache-2.0
//! The board's rules, as `dev cases` answers them: each reads its case's arguments in the published language's words, asks the board's rule, and writes its answer in the same words.
//!
//! A judged answer is `{"allowed": {…}}` or `{"refused": code}`; an engineer is an actor's id, or null.

use std::num::NonZeroU32;

use board_domain::{AgentFacts, Attempt, Engineer, Entering, Gate, Presence};
use cli::Ruled;
use serde::Deserialize;
use serde_json::{Value, json};
use wire::board::{ActorId, CheckState, Holder, Role};
use wire::{Code, Time};

use super::answer;

/// The arguments of `board.agent_move`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentMove {
    /// The role that the card leaves.
    from: Role,
    /// The role that it enters.
    to: Role,
    /// The time of the move.
    now: Time,
    /// What the table reads.
    facts: Facts,
}

/// The arguments of `board.agent_moves`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentMoves {
    /// The role that the card is in.
    from: Role,
    /// The time of the moves.
    now: Time,
    /// What the table reads.
    facts: Facts,
}

/// What the agent's table reads, as a case writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Facts {
    /// Whether the card's work waits for a person's yes.
    gate: GateWord,
    /// Whether the turn's attempt runs.
    attempt: AttemptWord,
    /// Who holds the card.
    holder: Holder,
    /// The revision of the card's brief.
    brief: Option<NonZeroU32>,
    /// The state of the card's check `signoff`.
    signoff: Option<wire::Open<CheckState>>,
    /// When the card was closed.
    closed_at: Option<Time>,
    /// The reopen window, in whole days.
    reopen_within_days: u32,
}

/// A gate, as a case writes it.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum GateWord {
    /// See [`Gate::Gated`].
    Gated,
    /// See [`Gate::Ungated`].
    Ungated,
    /// See [`Gate::Untyped`].
    Untyped,
}

/// An attempt, as a case writes it.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AttemptWord {
    /// See [`Attempt::Live`].
    Live,
    /// See [`Attempt::Ended`].
    Ended,
}

/// The arguments of `board.engineer_for`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EngineerFor {
    /// The card's entry.
    entering: EnteringWords,
    /// The card's number.
    number: NonZeroU32,
    /// The card's engineer now.
    current: Option<ActorId>,
    /// The engineers.
    engineers: Vec<EngineerWords>,
}

/// A card's entry, as a case writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnteringWords {
    /// The role that it leaves; null where the card is being created.
    from: Option<Role>,
    /// The role that it enters.
    to: Role,
    /// Whether its work waits for a person's yes.
    gate: GateWord,
    /// The person who moved it.
    mover: Option<ActorId>,
}

/// An engineer, as a case writes them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EngineerWords {
    /// The engineer.
    actor: ActorId,
    /// Whether they are present.
    presence: PresenceWord,
}

/// Presence, as a case writes it.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PresenceWord {
    /// See [`Presence::Present`].
    Present,
    /// See [`Presence::Absent`].
    Absent,
}

/// The arguments of `board.reassignee`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reassignee {
    /// The engineers.
    engineers: Vec<EngineerWords>,
    /// The card's number.
    number: NonZeroU32,
    /// The card's engineer now.
    current: Option<ActorId>,
}

/// Answers `board.agent_move`.
pub(super) fn agent_move(case: &Value) -> Ruled {
    answer(case, |args: AgentMove| {
        judged(board_domain::judge_agent_move(
            args.from,
            args.to,
            &facts(args.facts),
            args.now,
        ))
    })
}

/// Answers `board.agent_moves`.
pub(super) fn agent_moves(case: &Value) -> Ruled {
    answer(case, |args: AgentMoves| {
        let choices = board_domain::agent_choices(args.from, &facts(args.facts), args.now);
        Value::Array(
            choices
                .into_iter()
                .map(|(to, verdict)| json!([to, judged(verdict)]))
                .collect(),
        )
    })
}

/// Answers `board.engineer_for`.
pub(super) fn engineer_for(case: &Value) -> Ruled {
    answer(case, |args: EngineerFor| {
        let entering = Entering {
            from: args.entering.from,
            to: args.entering.to,
            gate: gate(args.entering.gate),
            mover: args.entering.mover,
        };
        let engineers = engineers(args.engineers);
        board_domain::engineer_for(&entering, args.number, args.current.as_ref(), &engineers)
            .map_or(
                Value::Null,
                |(engineer, how)| json!({"engineer": engineer, "how": how}),
            )
    })
}

/// Answers `board.reassignee`.
pub(super) fn reassignee(case: &Value) -> Ruled {
    answer(case, |args: Reassignee| {
        let engineers = engineers(args.engineers);
        json!(board_domain::reassignee(
            &engineers,
            args.number,
            args.current.as_ref()
        ))
    })
}

/// Writes a judgement: allowed, or refused with its code.
fn judged(verdict: Result<(), Code>) -> Value {
    match verdict {
        Ok(()) => json!({"allowed": {}}),
        Err(code) => json!({"refused": code}),
    }
}

/// Reads the agent's table's facts.
fn facts(facts: Facts) -> AgentFacts {
    AgentFacts {
        gate: gate(facts.gate),
        attempt: match facts.attempt {
            AttemptWord::Live => Attempt::Live,
            AttemptWord::Ended => Attempt::Ended,
        },
        holder: wire::Open::Known(facts.holder),
        brief: facts.brief,
        signoff: facts.signoff,
        closed_at: facts.closed_at,
        reopen_within_days: facts.reopen_within_days,
    }
}

/// Reads a gate.
const fn gate(word: GateWord) -> Gate {
    match word {
        GateWord::Gated => Gate::Gated,
        GateWord::Ungated => Gate::Ungated,
        GateWord::Untyped => Gate::Untyped,
    }
}

/// Reads the engineers.
fn engineers(words: Vec<EngineerWords>) -> Vec<Engineer> {
    words
        .into_iter()
        .map(|words| Engineer {
            actor: words.actor,
            presence: match words.presence {
                PresenceWord::Present => Presence::Present,
                PresenceWord::Absent => Presence::Absent,
            },
        })
        .collect()
}
