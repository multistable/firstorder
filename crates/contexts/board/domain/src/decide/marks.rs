// SPDX-License-Identifier: Apache-2.0
//! What marks a card: its tags, with the rules of a declared tag's group and setters; its links, of which `duplicate` is the kind that a rule judges; and its files.

use std::collections::{BTreeMap, BTreeSet};

use wire::access::Caller;
use wire::board::{
    Attach, CardEdited, FileAttached, Link, LinkAdded, LinkKind, LinkRemoved, Tag, TagAdded, TagId,
    TagRemoved, Target, Unlink, Untag,
};
use wire::log::Event;
use wire::policy::Over;
use wire::{Code, Open};

use super::pausing::reserved;
use super::who::{Refused, Who, actor, may, refuse, words};
use crate::card::Card;
use crate::given::{Declared, Given, Setter};
use crate::tags::{disagreement, in_effect};

/// Who may mark a card: an engineer, their laptop, and either kind of turn.
const MARKERS: &[Who] = &[Who::Engineer, Who::Laptop, Who::Build, Who::Investigation];

/// Decides a tag, and the type that a declared tag gives the card: a card carries no two tags in effect that disagree, as [`disagreement`] judges, and the refusal names the first key that they disagree over. A tag that the card carries plain, and that the policy declares now, is judged as a new one, since adding it again is how it gains its effect.
pub(super) fn tag(
    card: &Card,
    command: &Tag,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let declared = given.tags.get(&command.tag);
    may_set(&command.tag, declared, caller)?;
    let carried = card.tags.get(&command.tag);
    if carried.is_some_and(|added| !added.plain || declared.is_none()) {
        return Err(refuse(
            Code::Duplicate,
            &format!("The card carries the tag `{}` already.", command.tag),
        ));
    }
    if let Some(declared) = declared {
        let disagreeing = in_effect(card.tags.values(), &given.tags).find_map(|(beside, other)| {
            disagreement(declared, other)
                .first()
                .map(|first| (beside, *first))
        });
        if let Some((beside, first)) = disagreeing {
            return Err(refuse(
                Code::TagConflict,
                &match (first, declared.group.as_ref()) {
                    (Over::Group, Some(group)) => format!(
                        "The card carries `{beside}`, of the same group `{group}`, and a card carries one tag of a group at most: untag it first."
                    ),
                    (key, _) => format!(
                        "The card carries `{beside}`, whose `{}` differs from that of `{}`, and a card takes one `{}`: untag it first.",
                        key.name(),
                        command.tag,
                        key.name()
                    ),
                },
            ));
        }
    }
    let mut events = vec![Event::TagAdded(TagAdded {
        tag: command.tag.clone(),
        plain: declared.is_none(),
        reason: None,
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

/// Decides an untag, judged by the tag that the card carries: one in effect by its declaration, and one carried plain, or no longer declared, as a plain tag, whatever the policy declares of its id now, since removing it changes no effect. A tag that the card does not carry is judged by what the policy declares, and then refused `no_tag`.
pub(super) fn untag(
    card: &Card,
    command: &Untag,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let declared = judged_as(Some(card), &command.tag, &given.tags);
    may_set(&command.tag, declared, caller)?;
    if !card.tags.contains_key(&command.tag) {
        return Err(refuse(
            Code::NoTag,
            &format!(
                "The card carries no tag `{}`: there is nothing to remove.",
                command.tag
            ),
        ));
    }
    Ok(vec![Event::TagRemoved(TagRemoved {
        tag: command.tag.clone(),
        reason: None,
    })])
}

/// Returns the declaration by which removing the tag `id` is judged, among `declared`, the tags that the policy declares: that of a tag in effect on the card; none for one that the card carries plain, or that is no longer declared; and for one that the card does not carry, what the policy declares of it.
pub(crate) fn judged_as<'a>(
    card: Option<&Card>,
    id: &TagId,
    declared: &'a BTreeMap<TagId, Declared>,
) -> Option<&'a Declared> {
    match card.and_then(|card| card.tags.get(id)) {
        Some(carried) => in_effect([carried], declared)
            .next()
            .map(|(_, declaration)| declaration),
        None => declared.get(id),
    }
}

/// Returns whether `setter`, whom a declared tag names, is `caller`: a turn of the kind that it names, or the actor that it names.
pub(crate) fn names(setter: &Setter, caller: &Caller) -> bool {
    match (setter, caller) {
        (Setter::Kind(kind), Caller::Turn(turn)) => turn.kind == *kind,
        (Setter::Actor(setter), _) => *setter == actor(caller),
        (Setter::Kind(_), _) => false,
    }
}

/// Judges whether `caller` may add the tag `id` or remove it: one that is [`reserved`] by nobody, whatever the policy declares of it; a plain tag by whoever marks cards; a declared one, which carries an effect, by an engineer themself or by one of its setters, and never by a laptop's session, whoever its person is.
///
/// # Errors
///
/// Returns `reserved_tag` where nobody may, and `person_only` or `not_yours` where the caller may not.
pub(super) fn may_set(
    id: &TagId,
    declared: Option<&Declared>,
    caller: &Caller,
) -> Result<(), Refused> {
    may_set_by(id, declared, Who::of(caller), |setter| {
        names(setter, caller)
    })
}

/// Judges whether `who` may add the tag `id` or remove it, as [`may_set`] says, where `is` says whether a setter that the tag declares is the caller.
///
/// # Errors
///
/// Returns `reserved_tag`, `person_only` or `not_yours` where they may not.
pub(crate) fn may_set_by(
    id: &TagId,
    declared: Option<&Declared>,
    who: Who,
    is: impl Fn(&Setter) -> bool,
) -> Result<(), Refused> {
    reserved(id)?;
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
        | Who::Automation
        | Who::Platform => false,
    };
    if laptop {
        return Err(refuse(
            Code::PersonOnly,
            &format!(
                "The tag `{id}` carries an effect, so an engineer adds or removes it themself, or one of its setters does, never a laptop's session."
            ),
        ));
    }
    if who == Who::Engineer || declared.setters.iter().any(is) {
        Ok(())
    } else {
        Err(refuse(
            Code::NotYours,
            &format!("Only an engineer, or one of its setters, adds or removes the tag `{id}`."),
        ))
    }
}

/// Returns, for each tag of `ids` that a new card would be created with, in its order, what refuses it, judged as a `tag` would be beside the tags named before it: a tag named a second time, `duplicate`; one that `sets` refuses; and a declared tag, by `declared`, that disagrees with one named before it, `tag_conflict`, whose sentence names the first key that they disagree over. None for a tag that the card may carry. Every rule that judges the tags of a new card asks this: a create, and a plan's pieces.
pub(crate) fn new_tags(
    ids: &[TagId],
    declared: &BTreeMap<TagId, Declared>,
    sets: impl Fn(&TagId, Option<&Declared>) -> Result<(), Refused>,
) -> Vec<Option<Refused>> {
    let mut seen = BTreeSet::new();
    let mut standing: Vec<(&TagId, &Declared)> = Vec::new();
    ids.iter()
        .map(|id| {
            if !seen.insert(id) {
                return Some(refuse(
                    Code::Duplicate,
                    &format!("The tag `{id}` is named twice."),
                ));
            }
            let declaration = declared.get(id);
            if let Err(refused) = sets(id, declaration) {
                return Some(refused);
            }
            let declaration = declaration?;
            let disagreeing = standing.iter().find_map(|(other, earlier)| {
                disagreement(declaration, earlier)
                    .first()
                    .map(|first| (*other, *first))
            });
            if let Some((other, first)) = disagreeing {
                return Some(refuse(
                    Code::TagConflict,
                    &match (first, declaration.group.as_ref()) {
                        (Over::Group, Some(group)) => format!(
                            "The tags `{other}` and `{id}` are both of the group `{group}`, and a card carries one at most."
                        ),
                        (key, _) => format!(
                            "The tags `{other}` and `{id}` give two values of `{}`, and a card takes one.",
                            key.name()
                        ),
                    },
                ));
            }
            standing.push((id, declaration));
            None
        })
        .collect()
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
