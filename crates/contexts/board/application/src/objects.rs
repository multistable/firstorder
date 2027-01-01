// SPDX-License-Identifier: Apache-2.0
//! The configured objects, as a door reads them: each is taken from the policy kept last, which holds what was written of it, and from what the store keeps of it beside the policy, with each value in force that it left out.
//!
//! A collection is what its spec says of it, as [`Collected`], and [`read_object`] reads one object of any collection and [`list_objects`] a page of them. Access's check is asked of each reader, whatever sort of caller they are, for the permission that the collection's row of the table declares, before anything of an object is told, on what [`Collected::ON`] says. An organisation's settings, its tags and its repositories are the organisation's own and no board's, so [`permitted`] asks it once a request, at the organisation; and it asks of a reader of the whole policy each that such a read asks. The boards are asked of one by one, in `boards`, so that a closed one is told to nobody from whom it is hidden. [`write_settings`] writes the settings, and asks the check of its caller first too.

mod boards;
mod collected;
mod written;

use access_application::{Grants, Target};
use board_domain::etag;
use board_ports::{Failure, KeptObject, PolicyAndObjects, Store};
use wire::access::{OrganisationId, Permission};
use wire::endpoints::LONGEST_ANSWER;
use wire::object::{Id, Object};
use wire::{Code, Page, Refusal};

use crate::act::permitted::asking::Asking;
use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::read_failed;
use crate::in_force::access_failed;
use crate::judging::Judging;
use crate::policy::{none_kept, read_whole};
use crate::view::page::guidance;

pub use collected::{Collected, On};
pub use written::{SentWrite, Then, write_settings};

/// Which page of a collection a door asks for.
#[derive(Clone, Debug)]
pub struct PageAsked {
    /// The id after which the page begins, whether an object has it or not. None where it begins at the first.
    pub after: Option<Id>,
    /// The most objects that the page holds. None where it holds as many as a page may.
    pub limit: Option<usize>,
}

/// Returns a unit of `store` in which access's check, on the grants that the unit reads by `access`, says that `sender` holds each of `permissions` at their organisation, under `judging`. Whoever reads an object of the organisation's, or its whole policy, reads it in that unit, and drops it.
///
/// # Errors
///
/// `not_permitted` with the first of them, in their order, that `sender` does not hold; and `busy` or `bug` where a store failed, as a read is answered.
pub(crate) async fn permitted<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    permissions: &[Permission],
) -> Result<S::Unit, Box<Refusal>> {
    let asking = Asking {
        judging,
        sender: *sender,
        own: None,
    };
    let unit = store.begin().await.map_err(read_failed)?;
    let (unit, judged) = asking
        .holds_each(access, unit, permissions, Target::Organisation)
        .await
        .map_err(|failure| read_failed(access_failed(failure)))?;
    judged.map_err(|refused| unpermitted(&refused))?;
    Ok(unit)
}

/// Returns the refusal of an address that names no object of its collection that its caller may see, in the one sentence that never says which it was.
fn no_object() -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::NoObject,
        "The address names no object of its collection that the caller may see.",
    ))
}

/// Returns the id that `text`, a part of an address, is.
///
/// # Errors
///
/// `no_object` where it is none, since no object has it.
fn named(text: &str) -> Result<Id, Box<Refusal>> {
    text.parse().ok().ok_or_else(no_object)
}

/// Returns the object `id` of the collection `C` of the organisation of `sender`, whose store `store` is, where `sender` holds the collection's [`Collected::READ`] on what [`Collected::ON`] says, under `judging`: what the organisation wrote of it, as the policy kept last holds it, and each value in force that it left out. Its generation and its manager are what the store keeps of it beside that policy, of the same moment: the first and none until a write is kept.
///
/// # Errors
///
/// `not_permitted` where `sender` does not hold the permission, before anything is said of the object, but where the object is a board that is hidden from them, which is `no_object`; `no_object` where the policy holds none of that id, or `id` is no id; `busy` where a store did not answer in time or its connection went; `bug` where it keeps no policy, which the making of an organisation keeps, or one that does not read.
pub async fn read_object<C: Collected, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    id: &str,
) -> Result<Object<C>, Box<Refusal>> {
    let (unit, id) = match C::ON {
        On::Organisation => {
            let unit = permitted(store, access, judging, sender, &[C::READ]).await?;
            (unit, named(id)?)
        }
        On::Board => {
            let id = named(id)?;
            let asking = Asking {
                judging,
                sender: *sender,
                own: None,
            };
            let unit = store.begin().await.map_err(read_failed)?;
            let unit = boards::read_on(access, unit, &asking, C::READ, &id).await?;
            (unit, id)
        }
    };
    let (unit, kept) = store
        .policy_and_object(unit, C::COLLECTION, &id)
        .await
        .map_err(read_failed)?;
    drop(unit);
    let kept = kept.ok_or_else(none_kept).map_err(read_failed)?;
    let (_, policy) = read_whole(&kept.policy).map_err(read_failed)?;
    let spec = C::taken(policy).remove(&id).ok_or_else(no_object)?;
    object(sender.organisation, id, spec, kept.object).map_err(read_failed)
}

/// Returns the page that `asked` names of the collection `C` of the organisation of `sender`, each object as [`read_object`] returns it, in the order of their ids, all of one moment. Of a collection whose objects are boards it lists those on which `sender` holds the permission, and counts no other. It holds [`Page::MOST`] objects at the most, and ends before its answer passes [`LONGEST_ANSWER`], but that it always lists one where any stands there, so that whoever goes on from its last, whose id its `after` gives where more follow, always goes on.
///
/// # Errors
///
/// As [`read_object`] says, but `no_object`: a collection that holds nothing is an empty page, and so is one of boards of which `sender` reads none, who is refused nothing.
pub async fn list_objects<C: Collected, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    asked: &PageAsked,
) -> Result<Page<Object<C>>, Box<Refusal>> {
    let unit = match C::ON {
        On::Organisation => permitted(store, access, judging, sender, &[C::READ]).await?,
        On::Board => store.begin().await.map_err(read_failed)?,
    };
    let (unit, kept) = store
        .policy_and_objects(unit, C::COLLECTION)
        .await
        .map_err(read_failed)?;
    let kept = kept.ok_or_else(none_kept).map_err(read_failed)?;
    let PolicyAndObjects {
        policy,
        objects: mut beside,
    } = kept;
    let (_, policy) = read_whole(&policy).map_err(read_failed)?;
    let (specs, none) = match C::ON {
        On::Organisation => {
            drop(unit);
            (C::taken(policy), "The organisation has none.")
        }
        On::Board => {
            let asking = Asking {
                judging,
                sender: *sender,
                own: None,
            };
            let read = boards::read_of(access, unit, &asking, C::taken(policy)).await?;
            (read, "No board that the caller may read stands here.")
        }
    };
    let all = specs
        .into_iter()
        .map(|(id, spec)| {
            let kept = beside.remove(&id).unwrap_or(KeptObject::UNWRITTEN);
            object(sender.organisation, id, spec, kept)
        })
        .collect::<Result<Vec<Object<C>>, Failure>>()
        .map_err(read_failed)?;
    let start = asked
        .after
        .as_ref()
        .map_or(0, |after| all.partition_point(|object| object.id <= *after));
    let limit = asked.limit.unwrap_or(Page::<()>::MOST);
    Ok(Page::within(
        all,
        start,
        limit,
        LONGEST_ANSWER,
        |last| last.id.to_string(),
        |total, last| guidance(total, last, asked.after.as_ref(), none),
    ))
}

/// Returns the object `id` of the collection `C` of `organisation`: `spec`, what the policy holds of it, with each value in force that it leaves out, and the generation and the manager that `kept` holds beside it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the spec has no canonical text, and so no etag. Each spec is texts, words and whole numbers that are held exactly, so none is.
fn object<C: Collected>(
    organisation: &OrganisationId,
    id: Id,
    spec: C,
    kept: KeptObject,
) -> Result<Object<C>, Failure> {
    let KeptObject {
        generation,
        manager,
    } = kept;
    let defaults = spec.left_out(organisation, &id);
    let etag = etag(C::COLLECTION, &id, generation, manager.as_ref(), &spec).ok_or_else(|| {
        Failure::Corrupt(format!(
            "The object `{id}` of `{}` has no canonical text.",
            C::COLLECTION
        ))
    })?;
    Ok(Object::new(id, etag, generation, manager, spec, defaults))
}
