// SPDX-License-Identifier: Apache-2.0
//! The configured objects, as a door reads them: each is taken from the policy kept last, which holds what was written of it, and from what the store keeps of it beside the policy, with each value in force that it left out.
//!
//! An organisation's settings are the organisation's own and no board's, so [`settings`] is asked of an organisation and is handed no board; a collection whose objects are a board's, or are boards, hands its reader the board too. [`permitted`] asks access's check, of each reader and once a request, for the permission that the collection's row of the table declares, before anything of an object is told; and [`write_settings`] writes the settings, and asks the check of its caller first too.

mod written;

use access_application::{Grants, Target};
use board_domain::etag;
use board_ports::{Failure, KeptObject, Store};
use wire::Refusal;
use wire::access::{OrganisationId, Permission};
use wire::object::{Object, SettingsSpec};
use wire::policy::Settings;

use crate::act::permitted::asking::Asking;
use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;
use crate::policy::{none_kept, read_whole};

pub use written::{SentWrite, Then, write_settings};

/// Returns a unit of `store` in which access's check, on the grants that the unit reads by `access`, says that `sender` holds `permission` at their organisation, under `judging`. Whoever reads an object of the organisation's reads it in that unit, and drops it.
///
/// # Errors
///
/// `not_permitted` where `sender` does not hold it; and `busy` or `bug` where a store failed, as a read is answered.
async fn permitted<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    permission: Permission,
) -> Result<S::Unit, Box<Refusal>> {
    let asking = Asking {
        judging,
        sender: *sender,
        own: None,
    };
    let unit = store.begin().await.map_err(failed)?;
    let (unit, judged) = asking
        .holds(access, unit, permission, Target::Organisation)
        .await
        .map_err(|failure| failed(access_failed(failure)))?;
    judged.map_err(|refused| unpermitted(&refused))?;
    Ok(unit)
}

/// Returns the refusal that a failure of the store answers a read of an object.
fn failed(failure: Failure) -> Box<Refusal> {
    met(failure, Doing::Reading)
}

/// Returns the settings of the organisation of `sender`, whose store `store` is, as an object, where `sender` holds `settings.read` under `judging`: what the organisation wrote of them, as the policy kept last holds it, and each value in force that it left out, the program's own. Their generation and their manager are what the store keeps of them beside that policy, of the same moment: the first and none until a write is kept.
///
/// # Errors
///
/// `not_permitted` where `sender` does not hold `settings.read`; `busy` where a store did not answer in time or its connection went; `bug` where it keeps no policy, which the making of an organisation keeps, or one that does not read.
pub async fn settings<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    let unit = permitted(store, access, judging, sender, Permission::SettingsRead).await?;
    read_settings(store, unit, sender.organisation)
        .await
        .map_err(failed)
}

/// Returns what [`settings`] answers of `organisation`, as `unit` reads it, or the store's failure.
async fn read_settings<S: Store>(
    store: &S,
    unit: S::Unit,
    organisation: &OrganisationId,
) -> Result<Object<SettingsSpec>, Failure> {
    let (unit, kept) = store
        .policy_and_object(unit, SettingsSpec::COLLECTION, &SettingsSpec::id())
        .await?;
    drop(unit);
    let kept = kept.ok_or_else(none_kept)?;
    let (_, policy) = read_whole(&kept.policy)?;
    object(organisation, policy.settings, kept.object)
}

/// Returns the settings of `organisation` as an object: `spec`, what the policy holds of them, with each value in force that it leaves out, and the generation and the manager that `kept` holds beside it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the settings have no canonical text, and so no etag, which none are.
fn object(
    organisation: &OrganisationId,
    spec: SettingsSpec,
    kept: KeptObject,
) -> Result<Object<SettingsSpec>, Failure> {
    let id = SettingsSpec::id();
    let KeptObject {
        generation,
        manager,
    } = kept;
    let (_, defaults) = spec.in_force(&Settings::of_the_program(organisation));
    // The settings are texts and one whole number that is held exactly, so they always have an etag.
    let etag = etag(
        SettingsSpec::COLLECTION,
        &id,
        generation,
        manager.as_ref(),
        &spec,
    )
    .ok_or_else(|| Failure::Corrupt("The settings have no canonical text.".to_owned()))?;
    Ok(Object::new(id, etag, generation, manager, spec, defaults))
}
