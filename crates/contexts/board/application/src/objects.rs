// SPDX-License-Identifier: Apache-2.0
//! The configured objects, as a door reads them: each is taken from the policy kept last, which holds what was written of it, and from what the store keeps of it beside the policy, with each value in force that it left out.
//!
//! A collection is what its spec says of it, as [`Collected`], and [`read_object`] reads one object of any collection and [`list_objects`] a page of them. An organisation's settings and its tags are the organisation's own and no board's, so a read of them is asked of an organisation and is handed no board; a collection whose objects are a board's, or are boards, hands its reader the board too. [`permitted`] asks access's check, of each reader, whatever sort of caller they are, and once a request, for the permission that the collection's row of the table declares, before anything of an object is told, and it asks of a reader of the whole policy each that such a read asks; and [`write_settings`] writes the settings, and asks the check of its caller first too.

mod collected;
mod written;

use access_application::{Grants, Target};
use board_domain::etag;
use board_ports::{Failure, KeptObject, PolicyAndObjects, Store};
use wire::access::{OrganisationId, Permission};
use wire::endpoints::{AFTER, Address, LONGEST_ANSWER, PAGE_LIMIT};
use wire::object::{Id, Object};
use wire::{Code, Page, Refusal};

use crate::act::permitted::asking::Asking;
use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;
use crate::policy::{none_kept, read_whole};

pub use collected::Collected;
pub use written::{SentWrite, Then, write_settings};

/// Which page of a collection a door asks for.
#[derive(Clone, Debug)]
pub struct PageAsked {
    /// Where the door lists the collection, which a page that was cut names again for the next.
    pub at: Address,
    /// The id after which the page begins, whether an object has it or not. None where it begins at the first.
    pub after: Option<Id>,
    /// The most objects that the page holds. None where it holds as many as a page may.
    pub limit: Option<usize>,
}

impl PageAsked {
    /// Returns what the page, of a collection of `organisation` that holds `total` objects, says where more stand after the last that it lists, `last`: the address of the next page, whole. Where it lists nothing, and so has no last, it says that nothing stands there.
    fn guidance(&self, organisation: &OrganisationId, total: u32, last: Option<&Id>) -> String {
        match (last, &self.after) {
            (Some(last), _) => {
                let at = self.at.to_string().replace("{org}", organisation.as_str());
                let limit = self
                    .limit
                    .map_or_default(|limit| format!("&{PAGE_LIMIT}={limit}"));
                format!(
                    "More of the {total} stand after `{last}`: ask `{at}?{AFTER}={last}{limit}` for the next page."
                )
            }
            (None, Some(after)) => format!("Of the {total} in all, none stands after `{after}`."),
            (None, None) => "The organisation has none.".to_owned(),
        }
    }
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
    let unit = store.begin().await.map_err(failed)?;
    let (unit, judged) = asking
        .holds_each(access, unit, permissions, Target::Organisation)
        .await
        .map_err(|failure| failed(access_failed(failure)))?;
    judged.map_err(|refused| unpermitted(&refused))?;
    Ok(unit)
}

/// Returns the refusal that a failure of the store answers a read of an object, or of the whole policy.
pub(crate) fn failed(failure: Failure) -> Box<Refusal> {
    met(failure, Doing::Reading)
}

/// Returns the refusal of an address that names no object of its collection that its caller may see, in the one sentence that never says which it was.
fn no_object() -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::NoObject,
        "The address names no object of its collection that the caller may see.",
    ))
}

/// Returns the object `id` of the collection `C` of the organisation of `sender`, whose store `store` is, where `sender` holds the collection's [`Collected::READ`] under `judging`: what the organisation wrote of it, as the policy kept last holds it, and each value in force that it left out. Its generation and its manager are what the store keeps of it beside that policy, of the same moment: the first and none until a write is kept.
///
/// # Errors
///
/// `not_permitted` where `sender` does not hold the permission, before anything is said of the object; `no_object` where the policy holds none of that id, or `id` is no id; `busy` where a store did not answer in time or its connection went; `bug` where it keeps no policy, which the making of an organisation keeps, or one that does not read.
pub async fn read_object<C: Collected, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    id: &str,
) -> Result<Object<C>, Box<Refusal>> {
    let unit = permitted(store, access, judging, sender, &[C::READ]).await?;
    let id: Id = id.parse().ok().ok_or_else(no_object)?;
    let (unit, kept) = store
        .policy_and_object(unit, C::COLLECTION, &id)
        .await
        .map_err(failed)?;
    drop(unit);
    let kept = kept.ok_or_else(none_kept).map_err(failed)?;
    let (_, policy) = read_whole(&kept.policy).map_err(failed)?;
    let spec = C::taken(policy).remove(&id).ok_or_else(no_object)?;
    object(sender.organisation, id, spec, kept.object).map_err(failed)
}

/// Returns the page that `asked` names of the collection `C` of the organisation of `sender`, each object as [`read_object`] returns it, in the order of their ids, all of one moment. It holds [`Page::MOST`] objects at the most, and ends before its answer passes [`LONGEST_ANSWER`], but that it always lists one where any stands there, so that whoever goes on from its last, whose id its `after` gives where more follow, always goes on.
///
/// # Errors
///
/// As [`read_object`] says, but `no_object`: a collection that holds nothing is an empty page.
pub async fn list_objects<C: Collected, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    asked: &PageAsked,
) -> Result<Page<Object<C>>, Box<Refusal>> {
    let unit = permitted(store, access, judging, sender, &[C::READ]).await?;
    let (unit, kept) = store
        .policy_and_objects(unit, C::COLLECTION)
        .await
        .map_err(failed)?;
    drop(unit);
    let kept = kept.ok_or_else(none_kept).map_err(failed)?;
    let PolicyAndObjects {
        policy,
        objects: mut beside,
    } = kept;
    let (_, policy) = read_whole(&policy).map_err(failed)?;
    let all = C::taken(policy)
        .into_iter()
        .map(|(id, spec)| {
            let kept = beside.remove(&id).unwrap_or(KeptObject::UNWRITTEN);
            object(sender.organisation, id, spec, kept)
        })
        .collect::<Result<Vec<Object<C>>, Failure>>()
        .map_err(failed)?;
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
        |total, last| asked.guidance(sender.organisation, total, last.map(|object| &object.id)),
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
    let defaults = spec.left_out(organisation);
    let etag = etag(C::COLLECTION, &id, generation, manager.as_ref(), &spec).ok_or_else(|| {
        Failure::Corrupt(format!(
            "The object `{id}` of `{}` has no canonical text.",
            C::COLLECTION
        ))
    })?;
    Ok(Object::new(id, etag, generation, manager, spec, defaults))
}
