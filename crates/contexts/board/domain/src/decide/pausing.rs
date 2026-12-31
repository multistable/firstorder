// SPDX-License-Identifier: Apache-2.0
//! A card's pause, and the resume that lifts it: the tag [`PAUSED`], whose hold stops the card's turns, put on the card by `pause` and taken off it by `resume`, and named by no other command. An agent on an engineer's laptop pauses whatever its engineer may, and resumes what its engineer paused, by the one rule of what an agent lets go on, [`lets_go_on`].

use serde_json::{Map, Value, json};
use wire::Code;
use wire::access::Caller;
use wire::board::{Pause, Resume, TagAdded, TagId, TagRemoved};
use wire::log::Event;
use wire::policy::{PAUSED, Stops};

use super::who::{Refused, StoppedBy, Who, lets_go_on, may, refuse, words};
use crate::card::Card;
use crate::given::Given;

/// Refuses a tag that commands of its own put on a card and take off, which [`PAUSED`] alone is, to every other command that names it, whoever sends it.
///
/// # Errors
///
/// Returns `reserved_tag` where `id` is such a tag.
pub(super) fn reserved(id: &TagId) -> Result<(), Refused> {
    if id.as_str() == PAUSED {
        Err(refuse(
            Code::ReservedTag,
            "The tag `paused` is put on a card by `pause` and taken off it by `resume`, and no other command names it.",
        ))
    } else {
        Ok(())
    }
}

/// Decides a pause, of an engineer or of an agent on their laptop, on an open card or a closed one: it puts the tag on the card in effect. A tag that the card carries plain holds nothing, so a pause puts it in effect, as one that the card does not carry. A policy that declares no such tag with a hold of turns, as one that an earlier program kept may not, would have the pause hold nothing, so it is refused.
pub(super) fn pause(
    card: &Card,
    command: &Pause,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    an_engineers(caller, "pause a card", command.reason.as_deref())?;
    let holding = given.tags.iter().find(|(id, declared)| {
        let hold = declared.hold.as_ref();
        id.as_str() == PAUSED && hold.is_some_and(|hold| hold.what == Stops::Turns)
    });
    let Some((tag, _)) = holding else {
        return Err(refuse(
            Code::NoSuchMove,
            "The policy in force declares no tag `paused` with a hold of turns, so a pause would stop nothing.",
        ));
    };
    if let Some(added) = card.tags.get(tag).filter(|added| !added.plain) {
        let refused = refuse(Code::AlreadyPaused, "The card is paused already.");
        return Err(refused.with_details(standing(card, added)));
    }
    Ok(vec![Event::TagAdded(TagAdded {
        tag: tag.clone(),
        plain: false,
        reason: command.reason.clone(),
    })])
}

/// Decides a resume, of an engineer, or of an agent on their laptop where that engineer paused the card, as [`lets_go_on`] says: it takes the tag off the card, whoever put it there and by whatever command, one that the card carries plain too, since no other command takes it off. A plain tag stops nothing, so an agent takes it off whoever put it there.
pub(super) fn resume(
    card: &Card,
    command: &Resume,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    an_engineers(caller, "resume a card", command.reason.as_deref())?;
    let carried = card.tags.keys().find(|id| id.as_str() == PAUSED);
    let Some(tag) = carried else {
        return Err(refuse(
            Code::NotPaused,
            "The card is not paused: there is nothing to resume.",
        ));
    };
    if let Some(paused) = &card.paused {
        lets_go_on(StoppedBy::of(paused.by, &paused.via), caller, "pause")?;
    }
    Ok(vec![Event::TagRemoved(TagRemoved {
        tag: tag.clone(),
        reason: command.reason.clone(),
    })])
}

/// Judges that `caller` may `act`, which an engineer does, or an agent on their laptop, and that the `reason` that they give, if any, is in words.
fn an_engineers(caller: &Caller, act: &str, reason: Option<&str>) -> Result<(), Refused> {
    may(Who::of(caller), &[Who::Engineer, Who::Laptop], act)?;
    reason.map_or(Ok(()), |reason| words(reason, "reason"))
}

/// Returns what a refusal tells of the pause that stands on `card`, by the line that `added` its tag: since when, by whom, and why, where a pause said it.
fn standing(card: &Card, added: &TagAdded) -> Map<String, Value> {
    let paused = card.paused.iter();
    let when = paused.flat_map(|paused| [("since", json!(paused.at)), ("by", json!(paused.by))]);
    let why = added.reason.iter().map(|reason| ("reason", json!(reason)));
    when.chain(why)
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}
