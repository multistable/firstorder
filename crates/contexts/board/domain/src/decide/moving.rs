// SPDX-License-Identifier: Apache-2.0
//! A card's moves, and the acceptance and the decline that a move into waiting to start or dropped means: who may make each, by whose table, and the engineer that a card entering a role is given.

use wire::access::Caller;
use wire::board::{
    Accept, CardAccepted, CardAssigned, CardDeclined, CardMoved, CardType, CommentId, Decline,
    Event, Grounds, Move, Role, TagName, Why,
};
use wire::{Code, Open, Time};

use super::who::{Refused, Who, actor, may, refuse, words};
use crate::card::{Card, Decision, Standing};
use crate::citation::{Cited, judge_citation};
use crate::given::{Acceptance, Given};
use crate::moves::{
    AgentFacts, Attempt, Citing, Gate, Held, awaits_yes, judge_agent_move, judge_person_move,
    judge_platform_move, said,
};
use crate::round_robin::{Entering, engineer_for};

/// Returns whether the card's work waits for a person's yes: a tag on the card that gives its type says so where it does, else the board's word for the type. A card with no type, or one that the board does not know, is untyped.
#[must_use]
pub fn gate(card: &Card, given: &Given) -> Gate {
    gate_of(card.card_type.as_ref(), card.tags.keys(), given)
}

/// Returns the gate of a card of `card_type` that carries `tags`, as [`gate`] says.
pub(super) fn gate_of<'a>(
    card_type: Option<&CardType>,
    tags: impl Iterator<Item = &'a TagName>,
    given: &Given,
) -> Gate {
    let Some(card_type) = card_type else {
        return Gate::Untyped;
    };
    let mut tags = tags;
    let by_tag = tags
        .find_map(|name| {
            given
                .tags
                .get(name)
                .and_then(|declared| declared.card_type.as_ref())
                .filter(|typed| typed.is == *card_type)
        })
        .and_then(|typed| typed.gated);
    let gated = by_tag.or_else(|| given.board.types.get(card_type).map(|kind| kind.gated));
    match gated {
        Some(true) => Gate::Gated,
        Some(false) => Gate::Ungated,
        None => Gate::Untyped,
    }
}

/// Decides a move by any caller but the platform.
pub(super) fn move_card(
    card: &Card,
    command: &Move,
    caller: &Caller,
    given: &Given,
    now: Time,
) -> Result<Vec<Event>, Refused> {
    let who = Who::of(caller);
    let from = role(card, command.to)?;
    let to = command.to;
    may(
        who,
        &[
            Who::Engineer,
            Who::Reporter,
            Who::Laptop,
            Who::ReportersLaptop,
            Who::Build,
            Who::Investigation,
        ],
        "move a card",
    )?;
    let grounds = if let Some(turn) = super::who::turn(caller) {
        let cited = match command.cites {
            Some(comment) => Some(cite(card, comment, to, given)?),
            None => None,
        };
        let attempt = if turn.live {
            Attempt::Live
        } else {
            Attempt::Ended
        };
        let facts = facts(card, given, attempt, cited);
        judge_agent_move(from, to, &facts, now).map_err(|code| move_refusal(code, from, to))?
    } else {
        person_move(card, command, caller, from, given)?
    };
    Ok(moved(card, from, to, grounds, mover(caller), given))
}

/// Judges a person's move, or their laptop's, with the act that it means.
fn person_move(
    card: &Card,
    command: &Move,
    caller: &Caller,
    from: Role,
    given: &Given,
) -> Result<Grounds, Refused> {
    let to = command.to;
    let who = Who::of(caller);
    let means_a_yes_or_no = awaits_yes(from) && crate::citation::citable(to);
    if who.agent() && means_a_yes_or_no {
        return Err(refuse(
            Code::PersonOnly,
            &format!(
                "A move into {} accepts or declines the card, which only a person does, never a laptop's session.",
                said(to)
            ),
        ));
    }
    let role = match who {
        Who::Engineer | Who::Laptop => wire::access::Role::Engineer,
        Who::Reporter
        | Who::ReportersLaptop
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Platform => wire::access::Role::Reporter,
    };
    judge_person_move(from, to, role, &actor(caller), &card.reporter)
        .map_err(|code| move_refusal(code, from, to))?;
    if awaits_yes(from) && to == Role::WaitingToStart {
        someone_accepts(card, given)?;
    }
    Ok(command.cites.map_or(Grounds::Own, Grounds::Cited))
}

/// Decides the platform's own move.
pub(super) fn platform_move(
    card: &Card,
    to: Role,
    why: Why,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let from = role(card, to)?;
    let held = if card.held_by_a_person() {
        Held::ByAPerson
    } else {
        Held::ByTheProgram
    };
    judge_platform_move(from, to, why, held).map_err(|code| move_refusal(code, from, to))?;
    Ok(moved(
        card,
        from,
        to,
        Grounds::Platform(Open::Known(why)),
        None,
        given,
    ))
}

/// Decides an acceptance.
pub(super) fn accept(
    card: &Card,
    command: &Accept,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    yes_or_no(
        card,
        caller,
        given,
        Role::WaitingToStart,
        command.cites,
        "accept a card",
    )?;
    match card.decision {
        Decision::Accepted { brief_revision: _ } => {
            return Err(refuse(Code::Duplicate, "The card is accepted already."));
        }
        Decision::Awaited | Decision::Declined => {}
    }
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardAccepted(CardAccepted {
        brief_revision,
        cites: command.cites,
    })])
}

/// Decides a decline.
pub(super) fn decline(
    card: &Card,
    command: &Decline,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    yes_or_no(
        card,
        caller,
        given,
        Role::Dropped,
        command.cites,
        "decline a card",
    )?;
    if card.decision == Decision::Declined {
        return Err(refuse(Code::Duplicate, "The card is declined already."));
    }
    words(&command.reason, "reason")?;
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardDeclined(CardDeclined {
        brief_revision,
        cites: command.cites,
        reason: command.reason.clone(),
    })])
}

/// Judges who may say yes or no to the card: an engineer, or a turn that cites a person's words, judged as a turn's move that cites them is; never a laptop's session; and only while the card waits for a yes.
fn yes_or_no(
    card: &Card,
    caller: &Caller,
    given: &Given,
    to: Role,
    cites: Option<CommentId>,
    act: &str,
) -> Result<(), Refused> {
    let who = Who::of(caller);
    match who {
        Who::Build | Who::Investigation => {
            let Some(comment) = cites else {
                return Err(refuse(
                    Code::PersonOnly,
                    &format!("Only a person may {act}, or a turn that cites a person's words."),
                ));
            };
            cite(card, comment, to, given)?;
        }
        Who::Laptop | Who::ReportersLaptop => {
            return Err(refuse(
                Code::PersonOnly,
                &format!(
                    "A laptop's session may not {act}, citing or not: a person does it, or a turn that cites their words."
                ),
            ));
        }
        Who::Engineer | Who::Reporter | Who::Extension | Who::Platform => {
            may(who, &[Who::Engineer], act)?;
        }
    }
    let from = card.known_role();
    if !from.is_some_and(awaits_yes) {
        return Err(refuse(
            Code::NoSuchMove,
            "Only a card in intake or waiting for a yes is accepted or declined.",
        ));
    }
    someone_accepts(card, given)
}

/// Refuses an acceptance where a tag of the card says that no one accepts it, until a person takes the card over.
fn someone_accepts(card: &Card, given: &Given) -> Result<(), Refused> {
    let nobody = card
        .tags
        .keys()
        .filter_map(|name| given.tags.get(name))
        .any(|declared| declared.acceptance == Some(Acceptance::Nobody));
    if nobody && !card.held_by_a_person() {
        return Err(refuse(
            Code::NotYours,
            "A tag of the card says that no one accepts it until a person takes it over.",
        ));
    }
    Ok(())
}

/// Returns the brief's revision that an acceptance or a decline records: the one named, where the card's brief is at it; none where the card has no brief.
fn brief(
    card: &Card,
    named: std::num::NonZeroU32,
) -> Result<Option<std::num::NonZeroU32>, Refused> {
    match card.brief {
        None => Ok(None),
        Some(brief) if brief.revision == named => Ok(Some(named)),
        Some(brief) => Err(refuse(
            Code::NoBrief,
            &format!(
                "The card has no brief at revision {named}: its brief is at revision {}. Read it, and answer that one.",
                brief.revision
            ),
        )),
    }
}

/// Judges a citation of `comment` for a move into `to`, and returns it as the agent's table reads it.
fn cite(card: &Card, comment: CommentId, to: Role, given: &Given) -> Result<Citing, Refused> {
    let on_card = card
        .comments
        .get(&comment)
        .filter(|words| words.standing == Standing::Stands);
    let cited = on_card.map(|words| Cited {
        author: words.author,
        by: given.cited.unwrap_or(crate::given::Author::Agent),
        at: words.at,
    });
    judge_citation(
        to,
        cited.as_ref(),
        &card.reporter,
        card.brief.map(|brief| brief.at),
    )
    .map_err(|code| citation_refusal(code, to))?;
    let by = cited.map_or(crate::given::Author::Agent, |cited| cited.by);
    Ok(Citing {
        comment,
        author: cited.map_or(card.reporter, |cited| cited.author),
        by,
    })
}

/// Returns what the agent's table reads of the card.
fn facts(card: &Card, given: &Given, attempt: Attempt, cited: Option<Citing>) -> AgentFacts {
    AgentFacts {
        gate: gate(card, given),
        attempt,
        holder: card.holder.clone(),
        brief: card.brief.map(|brief| brief.revision),
        change_signoff: card.change_signoff,
        closed_at: card.closed.as_ref().map(|closed| closed.at),
        cited,
        reporter: card.reporter,
        reopen_within_days: given.board.reopen_within_days,
    }
}

/// Returns the role that the card is in, where the program knows it.
fn role(card: &Card, to: Role) -> Result<Role, Refused> {
    card.known_role().ok_or_else(|| {
        refuse(
            Code::NoSuchMove,
            &format!("The card is in a role that a newer program wrote, and this one knows no move from it into {}.", said(to)),
        )
    })
}

/// Returns the person who moved the card, where a person did.
fn mover(caller: &Caller) -> Option<wire::board::ActorId> {
    match Who::of(caller) {
        Who::Engineer | Who::Reporter => Some(actor(caller)),
        Who::Laptop
        | Who::ReportersLaptop
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Platform => None,
    }
}

/// Returns the events of a move: `card.moved`, and `card.assigned` where the entry gives the card an engineer.
fn moved(
    card: &Card,
    from: Role,
    to: Role,
    grounds: Grounds,
    mover: Option<wire::board::ActorId>,
    given: &Given,
) -> Vec<Event> {
    let entering = Entering {
        from: Some(from),
        to,
        gate: gate(card, given),
        mover,
    };
    let assigned = engineer_for(
        &entering,
        card.number,
        card.engineer.as_ref(),
        &given.engineers,
    );
    let mut events = vec![Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(to),
        grounds,
    })];
    if let Some((engineer, how)) = assigned {
        events.push(Event::CardAssigned(CardAssigned {
            engineer,
            how: Open::Known(how),
        }));
    }
    events
}

/// The sentence of each refusal that a table of moves gives, with `{from}` and `{to}` for the roles.
const MOVE_SENTENCES: &[(Code, &str)] = &[
    (
        Code::NotLive,
        "This turn's attempt has ended, so it no longer moves the card.",
    ),
    (
        Code::Taken,
        "A person took the card over, and no agent moves it until they hand it back.",
    ),
    (
        Code::NoBrief,
        "A move from {from} into {to} needs a brief, and the card has none.",
    ),
    (
        Code::PersonSignoff,
        "The card's work waits for a person's sign-off, which no agent gives: a move into {to} needs it.",
    ),
    (
        Code::ReopenWindow,
        "The card closed longer ago than the board's reopen window, so no agent takes it back into {to}.",
    ),
    (
        Code::PersonColumn,
        "A person moves a card into {to}, never an agent.",
    ),
    (
        Code::PersonAcceptance,
        "A move into {to} accepts the card, which only a person does, or an agent that cites an engineer's words.",
    ),
    (
        Code::PlatformColumn,
        "The platform moves a card into {to}, never an agent: it does so when the card's work calls for it.",
    ),
    (
        Code::BeforeAcceptance,
        "No person has accepted the card yet, so its work cannot begin: a move from {from} into {to} waits for the yes.",
    ),
    (Code::NoSuchMove, "No move leads from {from} to {to}."),
    (
        Code::NotYours,
        "A reporter may only withdraw their own card, by a move into dropped: a move from {from} into {to} is an engineer's.",
    ),
];

/// Returns the refusal of a move from `from` into `to`, with its sentence.
fn move_refusal(code: Code, from: Role, to: Role) -> Refused {
    let sentence = MOVE_SENTENCES
        .iter()
        .find(|(known, _)| *known == code)
        .map_or(
            "The move from {from} into {to} is refused.",
            |(_, sentence)| sentence,
        );
    refuse(
        code,
        &sentence
            .replace("{from}", said(from))
            .replace("{to}", said(to)),
    )
}

/// The sentence of each refusal that a citation gives, with `{to}` for the role that the move enters.
const CITATION_SENTENCES: &[(Code, &str)] = &[
    (
        Code::NotCitable,
        "A move into {to} takes no citation: only a move into waiting to start or dropped does.",
    ),
    (
        Code::NotOnCard,
        "The cited comment is not on the card, or was withdrawn.",
    ),
    (
        Code::NotAPerson,
        "The cited words are no person's, and only a person's words allow the move.",
    ),
    (
        Code::BeforeBrief,
        "The cited words came before the card's brief, which they would answer: cite words written after it.",
    ),
    (
        Code::NotAnEngineer,
        "The cited words are not an engineer's, and only an engineer's accept a card.",
    ),
    (
        Code::NotTheReporter,
        "The cited words are not the reporter's, and only the reporter's drop a card.",
    ),
];

/// Returns the refusal of a citation for a move into `to`, with its sentence.
pub(super) fn citation_refusal(code: Code, to: Role) -> Refused {
    let sentence = CITATION_SENTENCES
        .iter()
        .find(|(known, _)| *known == code)
        .map_or("The citation is refused.", |(_, sentence)| sentence);
    refuse(code, &sentence.replace("{to}", said(to)))
}
