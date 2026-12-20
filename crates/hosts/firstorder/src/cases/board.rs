// SPDX-License-Identifier: Apache-2.0
//! The board's rules, as `dev cases` answers them: each reads its case's arguments in the published language's words, asks the board's rule, and writes its answer in the same words.
//!
//! A judged answer is `{"allowed": {…}}` or `{"refused": code}`; an engineer is an actor's id, or null.

use std::num::NonZeroU32;

use board_domain::{
    AgentFacts, Attempt, Author, Cited, Citing, Engineer, Entering, Gate, Presence,
};
use cli::Ruled;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wire::access::Role as PersonRole;
use wire::board::{ActorId, CheckState, CommentId, Grounds, Holder, Role};
use wire::{Code, Outcome, Time};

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
    /// The state of the sign-off on the card's change.
    change_signoff: Option<CheckState>,
    /// When the card was closed.
    closed_at: Option<Time>,
    /// The comment that the move cites.
    cited: Option<CitedComment>,
    /// Who asked for the card.
    reporter: ActorId,
    /// The reopen window, in whole days.
    reopen_within_days: u32,
}

/// A cited comment, as the agent's table reads it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CitedComment {
    /// The comment.
    comment: CommentId,
    /// Who wrote it.
    author: ActorId,
    /// What sort of actor wrote it.
    by: ByWord,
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

/// The arguments of `board.citation`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Citation {
    /// The role that the move enters.
    to: Role,
    /// The cited comment. Absent where it is not on the card.
    cited: Option<CitedWords>,
    /// Who asked for the card.
    reporter: ActorId,
    /// When the card's brief was handed in.
    brief_at: Option<Time>,
}

/// A cited comment, as the citation's rule reads it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CitedWords {
    /// Who wrote it.
    author: ActorId,
    /// What sort of actor wrote it.
    by: ByWord,
    /// When it was written.
    at: Time,
}

/// What sort of actor wrote a comment, as a case writes it.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ByWord {
    /// A person whose role is owner.
    Owner,
    /// A person whose role is engineer.
    Engineer,
    /// A person whose role is reporter.
    Reporter,
    /// A person whose role is guest.
    Guest,
    /// An agent.
    Agent,
    /// An extension.
    Extension,
    /// The platform.
    Platform,
}

/// The arguments of `board.citable`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Citable {
    /// The role that the move enters.
    to: Role,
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
        let verdict =
            board_domain::judge_agent_move(args.from, args.to, &facts(args.facts), args.now);
        judged(verdict.map(|grounds| cites(&grounds)))
    })
}

/// Answers `board.agent_moves`.
pub(super) fn agent_moves(case: &Value) -> Ruled {
    answer(case, |args: AgentMoves| {
        let choices = board_domain::agent_choices(args.from, &facts(args.facts), args.now);
        Value::Array(
            choices
                .into_iter()
                .map(|(to, verdict)| json!([to, judged(verdict.map(|grounds| cites(&grounds)))]))
                .collect(),
        )
    })
}

/// Answers `board.citation`.
pub(super) fn citation(case: &Value) -> Ruled {
    answer(case, |args: Citation| {
        let cited = args.cited.map(|words| Cited {
            author: words.author,
            by: author(words.by),
            at: words.at,
        });
        let verdict =
            board_domain::judge_citation(args.to, cited.as_ref(), &args.reporter, args.brief_at);
        judged(verdict.map(|()| None))
    })
}

/// Answers `board.citable`.
pub(super) fn citable(case: &Value) -> Ruled {
    answer(case, |args: Citable| {
        Value::Bool(board_domain::citable(args.to))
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

/// Reads a case's arguments into `T`, and answers with what `rule` makes of them.
fn answer<T: DeserializeOwned>(case: &Value, rule: impl FnOnce(T) -> Value) -> Ruled {
    let Some(args) = case.get("args") else {
        return Ruled::Unreadable("gives no `args`.".to_owned());
    };
    match serde_json::from_value::<T>(args.clone()) {
        Ok(args) => Ruled::Outcome(Outcome::Ok(rule(args))),
        Err(error) => {
            Ruled::Unreadable(format!("gives `args` that the rule cannot read: {error}."))
        }
    }
}

/// Writes a judgement: allowed, with the comment it cites where it cites one, or refused with its code.
fn judged(verdict: Result<Option<CommentId>, Code>) -> Value {
    match verdict {
        Ok(cited) => match cited {
            Some(comment) => json!({"allowed": {"cites": comment}}),
            None => json!({"allowed": {}}),
        },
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
        change_signoff: facts.change_signoff,
        closed_at: facts.closed_at,
        cited: facts.cited.map(|cited| Citing {
            comment: cited.comment,
            author: cited.author,
            by: author(cited.by),
        }),
        reporter: facts.reporter,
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

/// Reads the sort of a comment's author.
const fn author(word: ByWord) -> Author {
    match word {
        ByWord::Owner => Author::Person(PersonRole::Owner),
        ByWord::Engineer => Author::Person(PersonRole::Engineer),
        ByWord::Reporter => Author::Person(PersonRole::Reporter),
        ByWord::Guest => Author::Person(PersonRole::Guest),
        ByWord::Agent => Author::Agent,
        ByWord::Extension => Author::Extension,
        ByWord::Platform => Author::Platform,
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

/// Returns the comment that a move's grounds cite, where they cite one.
const fn cites(grounds: &Grounds) -> Option<CommentId> {
    match grounds {
        Grounds::Cited(comment) => Some(*comment),
        Grounds::Platform(_) | Grounds::Own => None,
    }
}
