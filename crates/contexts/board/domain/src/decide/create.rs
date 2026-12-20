// SPDX-License-Identifier: Apache-2.0
//! The commands that make cards: create, and split, whose pieces are new cards that grow out of the one split.

use std::collections::BTreeSet;

use wire::access::Caller;
use wire::board::{
    CardAccepted, CardCreated, CardSplit, Create, Event, Holder, Priority, Role, Split, TagAdded,
    TagName,
};
use wire::{Code, Open};

use super::Written;
use super::marks::{may_set, one_value};
use super::moving::gate_of;
use super::who::{Refused, Who, actor, live, may, refuse, words};
use crate::card::Card;
use crate::given::{Acceptance, Declared, Given};
use crate::moves::awaits_yes;
use crate::round_robin::{Entering, engineer_for};

/// Decides a create: `card.created`, a `tag.added` for each tag, and `card.accepted` where one of the tags lets its creator accept and names the caller, a person or an extension.
pub(super) fn create(
    command: &Create,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Written>, Refused> {
    let who = Who::of(caller);
    may(
        who,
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
    if let Some(turn) = super::who::turn(caller) {
        live(turn)?;
    }
    words(&command.title, "title")?;
    let tags = tags(command, caller, given)?;
    let holder = holder(command, caller)?;
    let card_type = command.r#type.clone().or_else(|| {
        command
            .tags
            .iter()
            .filter_map(|name| given.tags.get(name))
            .find_map(|declared| declared.card_type.as_ref().map(|typed| typed.is.clone()))
    });
    let entering = Entering {
        from: None,
        to: Role::Intake,
        gate: gate_of(card_type.as_ref(), command.tags.iter(), given),
        mover: None,
    };
    let engineer = engineer_for(&entering, given.number, None, &given.engineers);
    let created = CardCreated {
        id: command.id,
        board: given.board.id.clone(),
        number: given.number,
        title: command.title.clone(),
        body: command.body.clone().unwrap_or_default(),
        r#type: card_type,
        priority: priority(command.priority)?,
        reporter: given.from_reporter.unwrap_or_else(|| actor(caller)),
        engineer: engineer.map(|(engineer, _)| engineer),
        holder: Open::Known(holder),
        role: Open::Known(Role::Intake),
        from: command.from,
    };
    let accepts = creator_accepts(command, caller, given);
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
fn creator_accepts(command: &Create, caller: &Caller, given: &Given) -> bool {
    let says_yes = match Who::of(caller) {
        Who::Engineer | Who::Reporter | Who::Extension => true,
        Who::Laptop | Who::ReportersLaptop | Who::Build | Who::Investigation | Who::Platform => {
            false
        }
    };
    says_yes
        && command
            .tags
            .iter()
            .filter_map(|name| given.tags.get(name))
            .any(|declared| match &declared.acceptance {
                Some(Acceptance::Creator(actors)) => actors.contains(&actor(caller)),
                Some(Acceptance::Engineer | Acceptance::Nobody) | None => false,
            })
}

/// Returns the tags that a create adds, each judged as a `tag` would be beside those named before it, with the day's cap of each route.
fn tags(command: &Create, caller: &Caller, given: &Given) -> Result<Vec<TagAdded>, Refused> {
    let mut seen = BTreeSet::new();
    let mut groups = BTreeSet::new();
    let mut named: Vec<(&TagName, &Declared)> = Vec::new();
    let mut added = Vec::new();
    for name in &command.tags {
        if !seen.insert(name.clone()) {
            return Err(refuse(
                Code::Duplicate,
                &format!("The tag `{name}` is named twice."),
            ));
        }
        let declared = given.tags.get(name);
        may_set(name, declared, caller)?;
        if let Some(group) = declared.and_then(|declared| declared.group.as_ref())
            && !groups.insert(group.clone())
        {
            return Err(refuse(
                Code::TagConflict,
                &format!(
                    "Two tags of the group `{group}` are named, and a card carries one at most."
                ),
            ));
        }
        if let Some(declared) = declared {
            let differs = named.iter().find_map(|(other, earlier)| {
                one_value(declared, earlier).map(|effect| (other, effect))
            });
            if let Some((other, effect)) = differs {
                return Err(refuse(
                    Code::TagConflict,
                    &format!(
                        "The tags `{other}` and `{name}` give two values of `{effect}`, and a card takes one."
                    ),
                ));
            }
            named.push((name, declared));
        }
        let cap = declared
            .and_then(|declared| declared.route.as_ref())
            .and_then(|route| route.cap_per_day);
        let today = given.today.get(name).copied().unwrap_or(0);
        if let Some(cap) = cap
            && today >= cap.get()
        {
            return Err(refuse(
                Code::OverCap,
                &format!(
                    "The tag `{name}` has brought its {cap} cards today, its cap: create the card tomorrow, or without the tag."
                ),
            ));
        }
        added.push(TagAdded {
            name: name.clone(),
            plain: declared.is_none(),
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

/// Decides a split's own event, `card.split`, of an open card past the gate alone: a card in a role that waits for a yes is accepted first, and the yes covers its pieces. Its pieces' events are [`pieces`].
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
    if card.known_role().is_some_and(awaits_yes) {
        return Err(refuse(
            Code::BeforeAcceptance,
            "A card in a role that waits for a yes is not split: it is accepted first, and the yes covers its pieces.",
        ));
    }
    if command.pieces.is_empty() {
        return Err(refuse(Code::Usage, "A split names one piece at least."));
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

/// Returns the events of each piece of a split, each about the piece: its `card.created`, numbered from the given number in their order, with the card's board, type, priority, reporter, engineer, holder and role; then a `tag.added` of each of the card's tags, as the card carries it, so that what a tag carries stands on every piece. A tag's cap for the day refuses none, since a piece is no new request; and a piece takes no decision of its own.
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
