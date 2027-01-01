// SPDX-License-Identifier: Apache-2.0
//! A card's pause, and the resume that lifts it: the tag [`PAUSED`], whose hold stops the card's turns, put on the card by `pause` and taken off it by `resume`, and named by no other command. An agent on an engineer's laptop pauses whatever its engineer may, and resumes what its engineer alone paused, by the one rule of what such an agent lets go on, [`lets_go_on`].

use wire::Code;
use wire::access::Caller;
use wire::board::{Pause, Resume, TagAdded, TagId, TagRemoved};
use wire::log::Event;
use wire::policy::{PAUSED, Stops};

use super::who::{Refused, Who, actor, lets_go_on, may, refuse, told, words};
use crate::card::{Card, StoppedBy};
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

/// Decides a pause, of an engineer or of an agent on their laptop, on an open card or a closed one: it puts the tag on the card in effect. A tag that the card carries plain holds nothing, so a pause puts it in effect, as one that the card does not carry. On a card that somebody else paused it writes the same line, and stands beside theirs; a second pause of one person's, by their own hand or by an agent of theirs, is refused, and told of the first. A policy that declares no such tag with a hold of turns, as one that an earlier program kept may not, would have the pause hold nothing, so it is refused.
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
    let own = StoppedBy::Actor(actor(caller));
    if let Some(standing) = card.pauses.iter().find(|pause| pause.whose() == own) {
        let refused = refuse(
            Code::AlreadyPaused,
            "You paused the card already, and your pause stands.",
        );
        return Err(refused.with_details(told(standing)));
    }
    Ok(vec![Event::TagAdded(TagAdded {
        tag: tag.clone(),
        plain: false,
        reason: command.reason.clone(),
    })])
}

/// Decides a resume, of an engineer, or of an agent on their laptop where that engineer alone paused the card, as [`lets_go_on`] says: it takes the tag off the card, and with it every pause that stands, whoever put it there and by whatever command, one that the card carries plain too, since no other command takes it off. A plain tag stops nothing, so an agent takes it off whoever put it there.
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
    lets_go_on(&card.pauses, caller, "pause")?;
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
