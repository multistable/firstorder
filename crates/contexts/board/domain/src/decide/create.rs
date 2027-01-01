// SPDX-License-Identifier: Apache-2.0
//! The commands that make cards: create, and split, whose pieces are new cards that grow out of the one split.

use std::collections::BTreeSet;

use wire::access::Caller;
use wire::board::{
    CardAccepted, CardCreated, CardSplit, Create, Holder, Priority, Role, Split, TagAdded,
};
use wire::log::Event;
use wire::{Code, Open};

use super::Written;
use super::channels::{owner_of, through};
use super::marks::{may_set, new_tags};
use super::moving::gate_of;
use super::who::{Refused, Who, actor, live, may, refuse, turn, words};
use crate::card::Card;
use crate::given::{Acceptance, Given};
use crate::moves::{awaits_yes, said};
use crate::round_robin::{Entering, engineer_for};
use crate::tags::in_effect;

/// Decides a create: `card.created`, with the channel that the card comes through and the owner that the channel's rule gives it, or for a turn's the reporter and the owner of the turn's own card, a `tag.added` for each tag, and `card.accepted` where one of the tags lets its creator accept and names the caller, a person or an extension.
pub(super) fn create(
    command: &Create,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Written>, Refused> {
    creates(caller)?;
    words(&command.title, "title")?;
    let channel = through(command, given)?;
    let tags = tags(command, caller, given)?;
    let holder = holder(command, caller)?;
    let card_type = command.r#type.clone().or_else(|| {
        in_effect(&tags, &given.tags)
            .find_map(|(_, declared)| declared.card_type.as_ref().map(|typed| typed.is.clone()))
    });
    let entering = Entering {
        from: None,
        to: Role::Intake,
        gate: gate_of(card_type.as_ref(), &tags, given),
        mover: None,
    };
    let engineer = engineer_for(&entering, given.number, None, &given.engineers);
    let reporter = given
        .turns_card
        .map(|own| own.reporter)
        .or(given.from_reporter)
        .unwrap_or_else(|| actor(caller));
    let created = CardCreated {
        id: command.id,
        board: given.board.id.clone(),
        number: given.number,
        title: command.title.clone(),
        body: command.body.clone().unwrap_or_default(),
        r#type: card_type,
        priority: priority(command.priority)?,
        reporter,
        engineer: engineer.map(|(engineer, _)| engineer),
        holder: Open::Known(holder),
        role: Open::Known(Role::Intake),
        from: command.from,
        channel: Some(channel.id.clone()),
        owner: Some(owner_of(channel, reporter, given)?),
    };
    let accepts = creator_accepts(&tags, caller, given);
    let mut events = vec![Event::CardCreated(created)];
    events.extend(tags.into_iter().map(Event::TagAdded));
    if accepts {
        events.push(Event::CardAccepted(CardAccepted {
            brief_revision: None,
            cites: None,
        }));
    }
    Ok(events
        .into_iter()
        .map(|event| Written {
            card: command.id,
            event,
        })
        .collect())
}

/// Refuses a caller who creates no card: one of a sort that creates none, and then a turn whose attempt has ended.
fn creates(caller: &Caller) -> Result<(), Refused> {
    may(
        Who::of(caller),
        &[
            Who::Engineer,
            Who::Reporter,
            Who::Laptop,
            Who::ReportersLaptop,
            Who::Investigation,
            Who::Extension,
            Who::Platform,
        ],
        "create a card",
    )?;
    turn(caller).map_or(Ok(()), live)
}

/// Refuses the create of a turn whose attempt has ended, as [`creates`] does, and passes every other caller.
pub(super) fn by_an_ended_turn(caller: &Caller) -> Result<(), Refused> {
    match turn(caller) {
        Some(turn) if !turn.live => creates(caller),
        Some(_) | None => Ok(()),
    }
}

/// Returns who holds a card as it is created: its creator where they take it, which only a person does, else the program.
fn holder(command: &Create, caller: &Caller) -> Result<Holder, Refused> {
    if command.take == Some(true) {
        may(
            Who::of(caller),
            &[Who::Engineer, Who::Laptop],
            "take a card as it is created",
        )?;
        Ok(Holder::Person {
            actor: actor(caller),
        })
    } else {
        Ok(Holder::Program)
    }
}

/// Returns whether creating the card accepts it: one of its tags lets its creator accept and names the caller among its actors, and the caller is a person, from a page, the command line or a connector, or an extension. A turn's, a laptop's and the platform's create never accepts: the card is created waiting.
fn creator_accepts(tags: &[TagAdded], caller: &Caller, given: &Given) -> bool {
    let says_yes = match Who::of(caller) {
        Who::Engineer | Who::Reporter | Who::Extension => true,
        Who::Laptop
        | Who::ReportersLaptop
        | Who::Build
        | Who::Investigation
        | Who::Automation
        | Who::Platform => false,
    };
    says_yes
        && in_effect(tags, &given.tags).any(|(_, declared)| match &declared.acceptance {
            Some(Acceptance::Creator(actors)) => actors.contains(&actor(caller)),
            Some(Acceptance::Engineer | Acceptance::Nobody) | None => false,
        })
}

/// Returns the tags that a create adds, each judged as [`new_tags`] judges a new card's, by whether `caller` may set it, and then by the day's cap of its route.
fn tags(command: &Create, caller: &Caller, given: &Given) -> Result<Vec<TagAdded>, Refused> {
    let judged = new_tags(&command.tags, &given.tags, |id, declared| {
        may_set(id, declared, caller)
    });
    let mut added = Vec::new();
    for (id, fault) in command.tags.iter().zip(judged) {
        if let Some(refused) = fault {
            return Err(refused);
        }
        let declared = given.tags.get(id);
        let cap = declared
            .and_then(|declared| declared.route.as_ref())
            .and_then(|route| route.cap_per_day);
        let today = given.today.get(id).copied().unwrap_or(0);
        if let Some(cap) = cap
            && today >= cap.get()
        {
            return Err(refuse(
                Code::OverCap,
                &format!(
                    "The tag `{id}` has brought its {cap} cards to the board today, its cap: create the card tomorrow, or without the tag."
                ),
            ));
        }
        added.push(TagAdded {
            tag: id.clone(),
            plain: declared.is_none(),
            reason: None,
        });
    }
    Ok(added)
}

/// Returns the priority that a card is created with: the one given, or 0, which says that no one has said.
fn priority(given: Option<Priority>) -> Result<Priority, Refused> {
    match given {
        Some(priority) => Ok(priority),
        None => Priority::try_from(0).map_err(|why| refuse(Code::Bug, &why)),
    }
}

/// Decides a split's own event, `card.split`, of an open card past the gate alone, that no pause holds: a card in a role that waits for a yes is refused, whatever was decided, by a sentence that names its role; and a paused one is, since its pieces would be paused by whoever split it, who may then resume what somebody else paused. Its pieces' events are [`pieces`].
pub(super) fn split(card: &Card, command: &Split, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Engineer, Who::Laptop, Who::Build],
        "split a card",
    )?;
    if card.closed.is_some() {
        return Err(refuse(
            Code::NoSuchMove,
            "The card is closed: only an open card is split, so reopen it first.",
        ));
    }
    if let Some(role) = card.known_role().filter(|role| awaits_yes(*role)) {
        return Err(refuse(
            Code::BeforeAcceptance,
            &format!(
                "A card in {} is not split: only a card past the gate is.",
                said(role)
            ),
        ));
    }
    if !card.pauses.is_empty() {
        return Err(refuse(
            Code::Held,
            "The card is paused, and a paused card is not split: it is split once it is resumed.",
        ));
    }
    if command.pieces.is_empty() {
        return Err(refuse(
            Code::BadRequest,
            "The split names no piece, and a split makes one new card at least. Send it again with at least one piece, each with the id that you make for it and its title.",
        ));
    }
    let mut seen = BTreeSet::new();
    for piece in &command.pieces {
        words(&piece.title, "piece's title")?;
        if piece.card == card.id || card.pieces.contains(&piece.card) || !seen.insert(piece.card) {
            return Err(refuse(
                Code::Duplicate,
                &format!(
                    "The piece `{}` names a card that exists, or is named twice.",
                    piece.card
                ),
            ));
        }
    }
    Ok(vec![Event::CardSplit(CardSplit {
        pieces: command.pieces.clone(),
    })])
}

/// Returns the events of each piece of a split, each about the piece: its `card.created`, numbered from the given number in their order, with the card's board, channel, type, priority, reporter, owner, engineer, holder and role; then a `tag.added` of each of the card's tags, as the card carries it, so that what a tag carries stands on every piece. A tag's cap for the day refuses none, since a piece is no new request; and a piece takes no decision of its own.
pub(super) fn pieces(card: &Card, command: &Split, given: &Given) -> Vec<Written> {
    (0_u32..)
        .zip(&command.pieces)
        .flat_map(|(offset, piece)| {
            let created = Event::CardCreated(CardCreated {
                id: piece.card,
                board: card.board.clone(),
                number: given.number.saturating_add(offset),
                title: piece.title.clone(),
                body: String::new(),
                r#type: card.card_type.clone(),
                priority: card.priority,
                reporter: card.reporter,
                engineer: card.engineer,
                holder: card.holder.clone(),
                role: card.role.clone(),
                from: Some(card.id),
                channel: Some(card.channel.clone()),
                owner: Some(card.owner),
            });
            std::iter::once(created)
                .chain(card.tags.values().cloned().map(Event::TagAdded))
                .map(|event| Written {
                    card: piece.card,
                    event,
                })
        })
        .collect()
}
