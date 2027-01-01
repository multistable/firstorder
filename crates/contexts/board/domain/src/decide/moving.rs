// SPDX-License-Identifier: Apache-2.0
//! A card's moves, and the acceptance and the decline that a move into waiting to start or dropped means: who may make each, by whose table, and the engineer that a card entering a role is given.

use wire::access::Caller;
use wire::board::{
    CardAssigned, CardMoved, CardType, Grounds, Move, PlatformCommand, Role, SIGNOFF, Subject,
    TagAdded, Why,
};
use wire::log::Event;
use wire::{Code, Open, Time};

use super::citing::{cite, on_card};
use super::decision::{Yes, judge_yes};
use super::who::{Refused, Who, actor, lets_go_on, may, refuse};
use crate::card::{Card, Decision};
use crate::given::Given;
use crate::moves::{
    AgentFacts, Attempt, Citing, Gate, Held, awaits_yes, judge_agent_move, judge_person_move,
    judge_platform_move, platform_moves, said,
};
use crate::round_robin::{Entering, engineer_for};
use crate::tags::in_effect;

/// Returns whether the card's work waits for a person's yes: a tag in effect on the card that gives its type says so where it does, else the board's word for the type. A card with no type, or one that the board does not know, is untyped.
#[must_use]
pub fn gate(card: &Card, given: &Given) -> Gate {
    gate_of(card.card_type.as_ref(), card.tags.values(), given)
}

/// Returns the gate of a card of `card_type` that carries `tags`, as [`gate`] says.
pub(super) fn gate_of<'a>(
    card_type: Option<&CardType>,
    tags: impl IntoIterator<Item = &'a TagAdded>,
    given: &Given,
) -> Gate {
    let Some(card_type) = card_type else {
        return Gate::Untyped;
    };
    let by_tag = in_effect(tags, &given.tags)
        .find_map(|(_, declared)| {
            declared
                .card_type
                .as_ref()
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
    let (grounds, yes) = if let Some(turn) = super::who::turn(caller) {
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
        let grounds =
            judge_agent_move(from, to, &facts, now).map_err(|code| move_refusal(code, from, to))?;
        (grounds, Yes::TurnsMove)
    } else {
        (person_move(card, command, caller, from)?, Yes::Persons)
    };
    judge_yes(card, from, to, yes, given)?;
    Ok(moved(card, from, to, grounds, mover(caller), given))
}

/// Judges a person's move, or their laptop's, with the act that it means: a laptop never accepts, declines or withdraws the card, which its person does, and moves a closed one only where it may reopen it, as [`lets_go_on`] says. A person moves by their own right, so the grounds are their own, and a comment that they cite must stand on the card.
fn person_move(
    card: &Card,
    command: &Move,
    caller: &Caller,
    from: Role,
) -> Result<Grounds, Refused> {
    let to = command.to;
    let who = Who::of(caller);
    if who.agent() {
        let withdraws = to == Role::Dropped && card.withdrawers().include(&actor(caller));
        let means = if withdraws {
            Some("withdraws")
        } else if awaits_yes(from) && to == Role::WaitingToStart {
            Some("accepts")
        } else if awaits_yes(from) && to == Role::Dropped {
            Some("declines")
        } else {
            None
        };
        if let Some(act) = means {
            return Err(refuse(
                Code::PersonOnly,
                &format!(
                    "A move from {} into {} {act} the card, which its person does, never their laptop's session.",
                    said(from),
                    said(to)
                ),
            ));
        }
    }
    let role = match who {
        Who::Engineer | Who::Laptop => wire::access::Role::Engineer,
        Who::Reporter
        | Who::ReportersLaptop
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Automation
        | Who::Platform => wire::access::Role::Reporter,
    };
    judge_person_move(from, to, role, &actor(caller), &card.withdrawers())
        .map_err(|code| move_refusal(code, from, to))?;
    on_card(card, command.cites)?;
    // A closed card that moves is opened again, or closed anew as its mover's.
    let closes = card.closed.iter().map(|closed| &closed.stop);
    lets_go_on(closes, caller, "close")?;
    Ok(Grounds::Own)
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
    judge_platform_move(from, to, why, held).map_err(|code| {
        if code == Code::NoSuchMove {
            refuse(
                code,
                &format!(
                    "The mover's table opens no move of this card from {} into {} for `{}`.",
                    said(from),
                    said(to),
                    why.name()
                ),
            )
        } else {
            move_refusal(code, from, to)
        }
    })?;
    follows(card, why)?;
    Ok(moved(
        card,
        from,
        to,
        Grounds::Platform(Open::Known(why)),
        None,
        given,
    ))
}

/// Returns the platform's moves that the board would make of `card` now, each whole, its target and its code, in the table's order: those that its table opens from the card's role under its holder, and whose decision or link the card carries, as [`decide_platform`](crate::decide_platform) judges them. None for a card in a role that the program does not know.
#[must_use]
pub fn platform_moves_open(card: &Card) -> Vec<PlatformCommand> {
    let Some(from) = card.known_role() else {
        return Vec::new();
    };
    let held = if card.held_by_a_person() {
        Held::ByAPerson
    } else {
        Held::ByTheProgram
    };
    platform_moves(from, held)
        .into_iter()
        .filter(|command| match command {
            PlatformCommand::Move { to: _, why } => follows(card, *why).is_ok(),
        })
        .collect()
}

/// Holds the platform's move to the decision that it follows, since the platform's moves make none: `accepted` follows a person's yes, and `declined` an engineer's no, already on the card; and `duplicate`, which decides nothing, to the card's link of that kind.
fn follows(card: &Card, why: Why) -> Result<(), Refused> {
    let accepted = match card.decision {
        Decision::Accepted { brief_revision: _ } => true,
        Decision::Awaited | Decision::Declined => false,
    };
    if why == Why::Accepted && !accepted {
        return Err(refuse(
            Code::BeforeAcceptance,
            "The card carries no yes for the platform to follow into waiting to start: a person accepts it, or a turn that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it.",
        ));
    }
    if why == Why::Declined && card.decision != Decision::Declined {
        return Err(refuse(
            Code::NoSuchMove,
            "No engineer has declined the card, so the platform has no no to follow into dropped: an engineer declines it.",
        ));
    }
    if why == Why::Duplicate {
        super::card::duplicate_link(card)?;
    }
    Ok(())
}

/// Returns what the agent's table reads of the card: its sign-off as the card's check [`SIGNOFF`] stands, which is that sign-off's one home.
fn facts(card: &Card, given: &Given, attempt: Attempt, cited: Option<Citing>) -> AgentFacts {
    let signoff = card.checks.iter().find(|on| {
        on.set.check.as_str() == SIGNOFF && on.set.subject == Open::Known(Subject::Card)
    });
    AgentFacts {
        gate: gate(card, given),
        attempt,
        holder: card.holder.clone(),
        brief: card.brief.map(|brief| brief.revision),
        signoff: signoff.map(|on| on.set.state.clone()),
        closed_at: card.closed.as_ref().map(|closed| closed.stop.at),
        cited,
        withdrawers: card.withdrawers(),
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
        | Who::Automation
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
        "A move into {to} accepts the card, which only a person does, or an agent that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it.",
    ),
    (
        Code::PlatformColumn,
        "The platform moves a card into {to}, never an agent: it does so when the card's work calls for it.",
    ),
    (
        Code::BeforeAcceptance,
        "The card stands in {from}, short of the gate: the mover's table opens no move of it from there into {to}.",
    ),
    (
        Code::NoSuchMove,
        "The mover's table opens no move of this card from {from} into {to}.",
    ),
    (
        Code::NotYours,
        "A person who is no engineer may only withdraw a card that they reported or own, by a move into dropped: this move from {from} into {to} is an engineer's.",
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
