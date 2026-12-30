// SPDX-License-Identifier: Apache-2.0
//! The configured objects, as a door reads them: each is taken from the policy kept last, which holds what was written of it, and from what the store keeps of it beside the policy, with each value in force that it left out.
//!
//! An organisation's settings are the organisation's own and no board's, so [`settings`] is asked of an organisation and is handed no board; a collection whose objects are a board's, or are boards, hands its reader the board too. No permission is asked of a reader yet: who may read an object is whoever shows a live token of its organisation, a laptop's or an automation's. [`write_settings`] writes them, and asks access's check of its caller first.

mod written;

use board_domain::etag;
use board_ports::{Failure, KeptObject, Store};
use wire::Refusal;
use wire::access::OrganisationId;
use wire::object::{Object, SettingsSpec};
use wire::policy::Settings;

use crate::failed::before_finish;
use crate::policy::{none_kept, read_whole};

pub use written::{SentWrite, Then, write_settings};

/// Returns the settings of `organisation`, whose store `store` is, as an object: what the organisation wrote of them, as the policy kept last holds it, and each value in force that it left out, the program's own. Their generation and their manager are what the store keeps of them beside that policy, of the same moment: the first and none until a write is kept.
///
/// # Errors
///
/// `busy` where the store did not answer in time or its connection went; `bug` where it keeps no policy, which the making of an organisation keeps, or one that does not read.
pub async fn settings<S: Store>(
    store: &S,
    organisation: &OrganisationId,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    read_settings(store, organisation)
        .await
        .map_err(|failure| Box::new(before_finish(failure)))
}

/// Returns what [`settings`] answers, or the store's failure.
async fn read_settings<S: Store>(
    store: &S,
    organisation: &OrganisationId,
) -> Result<Object<SettingsSpec>, Failure> {
    let unit = store.begin().await?;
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
