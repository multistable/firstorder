// SPDX-License-Identifier: Apache-2.0
//! A write of an organisation's settings, judged whole under the policy's lock and kept in one unit: the policy's next number, what the store keeps of the settings beside it, and the line that tells the change.

use access_application::{Asker, Grants, Resource, Target};
use board_domain::policy::problems;
use board_ports::{Failure, KeptObject, Line, PolicyAndObject, Store};
use serde_json::{Map, Value};
use wire::access::Permission;
use wire::log::Event;
use wire::object::{Expect, ManagedBy, Object, SettingsSpec, Write, judged};
use wire::policy::{ChangedObject, Policy, PolicyChanged, PolicyFile};
use wire::{Code, Location, Problem, Refusal};

use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::{unwritten, unwritten_at_finish};
use crate::in_force::access_failed;
use crate::judging::Judging;
use crate::objects::object;
use crate::policy::{none_kept, read_whole};

/// A write of an object as its door hands it over.
#[derive(Clone, Copy, Debug)]
pub struct SentWrite<'a> {
    /// Its body, as the client sent it.
    pub body: &'a Value,
    /// What it expects of the object as held.
    pub expect: &'a Expect,
    /// The manager that writes. None for a person, who writes by hand.
    pub writer: Option<&'a ManagedBy>,
    /// The manager that the writer hands the object to. None where the write leaves it whose it is.
    pub hands_to: Option<&'a ManagedBy>,
    /// What becomes of it once it is judged.
    pub then: Then,
}

/// What becomes of a write that was judged and not refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// It is kept.
    Keep,
    /// Nothing of it is kept: its caller asks what it would make, or what refuses it.
    KeepNothing,
}

/// Why a write was not answered with the object that it makes: the refusal, a failure of the store before the unit finished among them.
struct Unwritten(Box<Refusal>);

impl From<Failure> for Unwritten {
    fn from(failure: Failure) -> Self {
        Self(Box::new(unwritten(failure)))
    }
}

impl From<Box<Refusal>> for Unwritten {
    fn from(refusal: Box<Refusal>) -> Self {
        Self(refusal)
    }
}

/// Writes the settings of the organisation of `sender` as `sent` says, where access's check permits it on the grants that the write's unit reads by `access`, and answers the settings as the write leaves them.
///
/// It locks the policy, reads the last kept with what is kept of the settings, and judges the write by them: the caller first, then the body and the policy that the write would leave, each problem said at once, and then the write's manager, its etag and its fixed fields. A write that changes the spec or the manager keeps the policy's next number, what is kept of the settings beside it, whose generation a change of the spec alone raises, and the line `policy.changed`, all in the one unit. One that changes neither, and one that is to keep nothing, answers the same object and writes nothing.
///
/// `judging` gives the check whom the policy lists. A policy kept since it was read judges the write all the same, where it lists the same people: so of two writes to two objects at once, neither is refused for the other.
///
/// The text of `settings.toml` is written anew from the spec where the spec changes, so a comment that a person wrote in it goes.
///
/// # Errors
///
/// `not_permitted` where the caller may not change the settings; `invalid` where the body does not read, where the policy that it would leave does not hold, or where it changes a fixed field, with each problem at its place in the body, or in another file of the policy; `already_exists` where it asks to make the settings, which are always there; `managed_elsewhere` where another manager manages them; `stale` where they are not held at the etag that the write expects; `busy` where the policy's people changed after `judging` was read, or the store did not answer in time or its connection went before the unit finished, and nothing of the write was kept; `busy` too where the connection went, or did not answer in time, as the unit finished, which leaves it unknown whether the write was kept, so that its caller reads the settings again; and `bug` where the store keeps no policy that reads, or the program broke a bound of its own.
pub async fn write_settings<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &SentWrite<'_>,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    write(store, access, judging, sender, sent)
        .await
        .map_err(|Unwritten(refusal)| refusal)
}

/// Does what [`write_settings`] says.
async fn write<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &SentWrite<'_>,
) -> Result<Object<SettingsSpec>, Unwritten> {
    let id = SettingsSpec::id();
    let unit = store.lock_policy(store.begin().await?).await?;
    let (unit, kept) = store
        .policy_and_object(unit, SettingsSpec::COLLECTION, &id)
        .await?;
    let kept = kept.ok_or_else(none_kept)?;
    let (_, policy) = read_whole(&kept.policy)?;
    let unit = may_write(access, unit, judging, sender, &policy).await?;
    let held = object(
        sender.organisation,
        id.clone(),
        policy.settings.clone(),
        kept.object.clone(),
    )?;
    let write = Write::read_and_judge(&id, sent.body, |spec| left_by(&policy, spec))?;
    let manager = judged(Some(&held), sent.expect, sent.writer, sent.hands_to, &write)?;
    let next = KeptObject {
        generation: if write.spec == policy.settings {
            kept.object.generation
        } else {
            kept.object.generation.next().ok_or_else(|| {
                Failure::Corrupt(
                    "The settings are at the greatest generation that there is.".to_owned(),
                )
            })?
        },
        manager,
    };
    let answer = object(sender.organisation, id, write.spec, next.clone())?;
    if sent.then == Then::KeepNothing || next == kept.object {
        // The unit wrote nothing, and is dropped.
        return Ok(answer);
    }
    let unit = keep(store, unit, sender, sent.writer, &kept, &answer, next).await?;
    store
        .finish(unit)
        .await
        .map_err(|failure| Box::new(unwritten_at_finish(failure)))?;
    Ok(answer)
}

/// Returns `unit` where the caller of `sender` may change the settings, by access's check on the grants that `unit` reads, and on whom `judging` lists, who are those of `policy`, the last kept.
///
/// # Errors
///
/// `not_permitted` as the check says; `busy` where `policy` has other people than `judging`; and access's failure.
async fn may_write<Unit, G: Grants<Unit>>(
    access: &G,
    unit: Unit,
    judging: &Judging,
    sender: &Sender<'_>,
    policy: &Policy,
) -> Result<Unit, Unwritten> {
    if judging.people != policy.people {
        return Err(Unwritten(Box::new(Refusal::new(
            Code::Busy,
            "The policy's people changed after the caller was read and before the write was judged, and nothing of the write was kept. Send the same write again.",
        ))));
    }
    let asker = Asker {
        organisation: sender.organisation,
        caller: sender.caller,
        listed: &judging.listed,
        cites: None,
        board: None,
    };
    let resource = Resource {
        organisation: sender.organisation.clone(),
        target: Target::Organisation,
    };
    let (unit, checked) = access_application::permitted(
        access,
        unit,
        &asker,
        &[Permission::SettingsManage],
        &resource,
    )
    .await
    .map_err(access_failed)?;
    checked.map_err(|refused| unpermitted(&refused))?;
    Ok(unit)
}

/// Returns the problems of the policy that a write of `spec` would leave of `policy`: those of the settings at their place in the write's body, in no file, and any other in its own file.
fn left_by(policy: &Policy, spec: &SettingsSpec) -> Vec<Problem> {
    let left = Policy {
        settings: spec.clone(),
        ..policy.clone()
    };
    problems(&left)
        .into_iter()
        .map(|problem| {
            if problem.file.as_deref() != Some(PolicyFile::Settings.name()) {
                return problem;
            }
            let pointer = match &problem.location {
                Location::Value { pointer } => format!("/spec{pointer}"),
                Location::Whole | Location::Text { line: _, column: _ } => "/spec".to_owned(),
            };
            Problem::at(Location::Value { pointer }, &problem.message)
        })
        .collect()
}

/// Keeps `answer`, the settings that a write by `writer` makes, in `unit`: the policy's next number, whose files are those of `kept` but for a changed `settings.toml`; `next`, what the store keeps of the settings beside it; and the line, which the policy of `kept` judged. Hands the unit back.
///
/// # Errors
///
/// The store's failure.
async fn keep<S: Store>(
    store: &S,
    unit: S::Unit,
    sender: &Sender<'_>,
    writer: Option<&ManagedBy>,
    kept: &PolicyAndObject,
    answer: &Object<SettingsSpec>,
    next: KeptObject,
) -> Result<S::Unit, Failure> {
    let mut files = kept.policy.files.clone();
    if next.generation != kept.object.generation {
        let text = answer
            .spec
            .text()
            .ok_or_else(|| unsaid("The settings have no text as a file of the policy."))?;
        files.insert(PolicyFile::Settings.name().to_owned(), text);
    }
    let (unit, number) = store.keep_policy(unit, &files).await?;
    let unit = store
        .keep_object(unit, SettingsSpec::COLLECTION, &answer.id, &next)
        .await?;
    let written = fields(&answer.spec)
        .ok_or_else(|| unsaid("The settings are no JSON object, as a line holds a spec."))?;
    let changed = PolicyChanged {
        number,
        manager: writer.cloned(),
        changed: vec![ChangedObject {
            collection: SettingsSpec::COLLECTION.to_owned(),
            id: answer.id.clone(),
            written: Some(written),
            managed_by: next.manager,
        }],
    };
    let line = Line {
        card: None,
        event: Event::PolicyChanged(changed),
        actor: *sender.caller.actor(),
        via: sender.caller.via(),
        policy: kept.policy.number,
        cause: None,
    };
    let (unit, _) = store.now(unit).await?;
    let (unit, _) = store.append(unit, &[line]).await?;
    Ok(unit)
}

/// Returns the fields of `spec` as JSON; none where it is written as no object, which no settings are.
fn fields(spec: &SettingsSpec) -> Option<Map<String, Value>> {
    serde_json::to_value(spec).ok()?.as_object().cloned()
}

/// Returns the failure that `sentence` says, of settings that cannot be written, which none are.
fn unsaid(sentence: &str) -> Failure {
    Failure::Corrupt(sentence.to_owned())
}
