// SPDX-License-Identifier: Apache-2.0
//! What marks a card: its tags, with the rules of a declared tag's group and setters; its links, of which `duplicate` is the kind that a rule judges; and its files.

use wire::access::Caller;
use wire::board::{
    Attach, CardEdited, Event, FileAttached, Link, LinkAdded, LinkKind, LinkRemoved, Tag, TagAdded,
    TagName, TagRemoved, Target, Unlink, Untag,
};
use wire::{Code, Open};

use super::who::{Refused, Who, actor, may, refuse, words};
use crate::card::Card;
use crate::given::{Declared, Given, Setter};

/// Who may mark a card: an engineer, their laptop, and either kind of turn.
const MARKERS: &[Who] = &[Who::Engineer, Who::Laptop, Who::Build, Who::Investigation];

/// Decides a tag, and the type that a declared tag gives the card: a card carries one tag of a group at most, and one value of each effect that [`one_value`] names.
pub(super) fn tag(
    card: &Card,
    command: &Tag,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let declared = given.tags.get(&command.name);
    may_set(&command.name, declared, caller)?;
    if card.tags.contains_key(&command.name) {
        return Err(refuse(
            Code::Duplicate,
            &format!("The card carries the tag `{}` already.", command.name),
        ));
    }
    if let Some(group) = declared.and_then(|declared| declared.group.as_ref()) {
        let beside = card.tags.keys().find(|name| {
            given.tags.get(*name).and_then(|other| other.group.as_ref()) == Some(group)
        });
        if let Some(beside) = beside {
            return Err(refuse(
                Code::TagConflict,
                &format!(
                    "The card carries `{beside}`, of the same group `{group}`, and a card carries one tag of a group at most: untag it first."
                ),
            ));
        }
    }
    if let Some(declared) = declared {
        let differs = card.tags.keys().find_map(|beside| {
            given
                .tags
                .get(beside)
                .and_then(|other| one_value(declared, other))
                .map(|effect| (beside, effect))
        });
        if let Some((beside, effect)) = differs {
            return Err(refuse(
                Code::TagConflict,
                &format!(
                    "The card carries `{beside}`, whose `{effect}` differs from that of `{}`, and a card takes one `{effect}`: untag it first.",
                    command.name
                ),
            ));
        }
    }
    let mut events = vec![Event::TagAdded(TagAdded {
        name: command.name.clone(),
        plain: declared.is_none(),
    })];
    let typed = declared
        .and_then(|declared| declared.card_type.as_ref())
        .map(|tag_type| tag_type.is.clone())
        .filter(|card_type| card.card_type.as_ref() != Some(card_type));
    if let Some(card_type) = typed {
        events.push(Event::CardEdited(CardEdited {
            title: None,
            body: None,
            r#type: Some(card_type),
            priority: None,
        }));
    }
    Ok(events)
}

/// Returns the effect that two declared tags give two values of, of those that take one value on a card: `route`, `type`, `accept` and `runner`, by the words of the policy's file. Absent where they agree on each, or one of them says nothing of it.
pub(super) fn one_value(declared: &Declared, other: &Declared) -> Option<&'static str> {
    /// Returns whether both give a value, and they differ.
    fn differ<T: PartialEq>(one: Option<&T>, other: Option<&T>) -> bool {
        one.zip(other).is_some_and(|(one, other)| one != other)
    }
    [
        (
            "route",
            differ(declared.route.as_ref(), other.route.as_ref()),
        ),
        (
            "type",
            differ(declared.card_type.as_ref(), other.card_type.as_ref()),
        ),
        (
            "accept",
            differ(declared.acceptance.as_ref(), other.acceptance.as_ref()),
        ),
        (
            "runner",
            differ(declared.runner.as_ref(), other.runner.as_ref()),
        ),
    ]
    .into_iter()
    .find_map(|(effect, differs)| differs.then_some(effect))
}

/// Decides an untag.
pub(super) fn untag(
    card: &Card,
    command: &Untag,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may_set(&command.name, given.tags.get(&command.name), caller)?;
    if !card.tags.contains_key(&command.name) {
        return Err(refuse(
            Code::NoTag,
            &format!(
                "The card carries no tag `{}`: there is nothing to remove.",
                command.name
            ),
        ));
    }
    Ok(vec![Event::TagRemoved(TagRemoved {
        name: command.name.clone(),
    })])
}

/// Judges whether `caller` may add the tag `name` or remove it: a plain tag by whoever marks cards; a declared one, which carries an effect, by an engineer themself or by one of its setters, and never by a laptop's session, whoever its person is.
///
/// # Errors
///
/// Returns `person_only` or `not_yours` where the caller may not.
pub(super) fn may_set(
    name: &TagName,
    declared: Option<&Declared>,
    caller: &Caller,
) -> Result<(), Refused> {
    let who = Who::of(caller);
    let Some(declared) = declared else {
        return may(who, MARKERS, "tag a card");
    };
    let laptop = match who {
        Who::Laptop | Who::ReportersLaptop => true,
        Who::Engineer
        | Who::Reporter
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Platform => false,
    };
    if laptop {
        return Err(refuse(
            Code::PersonOnly,
            &format!(
                "The tag `{name}` carries an effect, so an engineer adds or removes it themself, or one of its setters does, never a laptop's session."
            ),
        ));
    }
    let setter = declared
        .setters
        .iter()
        .any(|setter| match (setter, caller) {
            (Setter::Kind(kind), Caller::Turn(turn)) => turn.kind == *kind,
            (Setter::Actor(setter), _) => *setter == actor(caller),
            (Setter::Kind(_), _) => false,
        });
    if who == Who::Engineer || setter {
        Ok(())
    } else {
        Err(refuse(
            Code::NotYours,
            &format!("Only an engineer, or one of its setters, adds or removes the tag `{name}`."),
        ))
    }
}

/// Decides a link.
pub(super) fn link(card: &Card, command: &Link, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), MARKERS, "link a card")?;
    if card.links.contains_key(&command.link) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a link of this id already.",
        ));
    }
    if command.kind == LinkKind::duplicate() {
        match &command.target {
            Target::Card(other) if *other != card.id => {}
            Target::Card(_) | Target::Address(_) => {
                return Err(refuse(
                    Code::BadRef,
                    "A link of the kind `duplicate` points at another card, by its id.",
                ));
            }
        }
    }
    Ok(vec![Event::LinkAdded(LinkAdded {
        link: command.link,
        kind: command.kind.clone(),
        target: Open::Known(command.target.clone()),
    })])
}

/// Decides an unlink.
pub(super) fn unlink(
    card: &Card,
    command: &Unlink,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), MARKERS, "unlink a card")?;
    if !card.links.contains_key(&command.link) {
        return Err(refuse(Code::NoLink, "The card has no link of this id."));
    }
    words(&command.reason, "reason")?;
    Ok(vec![Event::LinkRemoved(LinkRemoved {
        link: command.link,
        reason: command.reason.clone(),
    })])
}

/// Decides an attachment of a file that the store holds.
pub(super) fn attach(
    card: &Card,
    command: &Attach,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[
            Who::Engineer,
            Who::Reporter,
            Who::Laptop,
            Who::ReportersLaptop,
            Who::Build,
            Who::Investigation,
        ],
        "attach a file",
    )?;
    if card.files.contains_key(&command.file) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a file of this id already.",
        ));
    }
    let Some(stored) = given
        .file
        .as_ref()
        .filter(|stored| stored.file == command.file)
    else {
        return Err(refuse(
            Code::BadRef,
            "No file of this id is stored: upload its bytes first.",
        ));
    };
    Ok(vec![Event::FileAttached(FileAttached {
        file: stored.file,
        name: stored.name.clone(),
        media_type: stored.media_type.clone(),
        bytes: stored.bytes,
        sha256: stored.sha256.clone(),
    })])
}
