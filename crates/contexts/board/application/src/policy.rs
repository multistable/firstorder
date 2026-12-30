// SPDX-License-Identifier: Apache-2.0
//! The policy in force: a folder's files, kept as the next policy where they differ from the last kept; and the last kept, read, or told whole as it was written.

mod shown;

use std::collections::BTreeMap;

use board_ports::{Failure, KeptPolicy, Store};
use wire::board::PolicyNumber;
use wire::policy::Policy;

pub use shown::whole_policy;

/// Returns the last policy that `store` kept, read whole, with its number.
///
/// # Errors
///
/// The store's failure; [`Failure::Corrupt`] where it keeps no policy, which the making of an organisation keeps, or one that does not read.
pub(crate) async fn kept_last<S: Store>(store: &S) -> Result<(PolicyNumber, Policy), Failure> {
    let unit = store.begin().await?;
    let (unit, kept) = store.policy(unit).await?;
    drop(unit);
    read_whole(&kept.ok_or_else(none_kept)?)
}

/// Returns the failure of a store that keeps no policy.
pub(crate) fn none_kept() -> Failure {
    Failure::Corrupt(
        "The store keeps no policy, which the making of an organisation keeps.".to_owned(),
    )
}

/// Returns the policy that `kept` holds, the last that the store kept, read whole, with its number.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it does not read.
pub(crate) fn read_whole(kept: &KeptPolicy) -> Result<(PolicyNumber, Policy), Failure> {
    let policy = Policy::read(&kept.files).map_err(|refusal| {
        Failure::Corrupt(format!(
            "The policy kept last, number {}, does not read: {refusal}",
            kept.number.get()
        ))
    })?;
    Ok((kept.number, policy))
}

/// Keeps `files`, each policy file's text under its file's name, as the next policy where they differ from the last kept, in a unit of its own, and returns the number of the policy in force: theirs, or the last kept where it holds the same texts. The unit locks the policy before it reads the last, so that one that finds another keeping a policy waits for it, and compares the files with the policy that the other kept.
///
/// # Errors
///
/// [`Failure::Misused`] for files that do not read as a policy; [`Failure::Corrupt`] where the last policy kept does not read; [`Failure::Busy`] where a writer that took no lock kept the next policy first, and as anywhere; and [`Failure::Lost`] as anywhere. After a connection lost as the unit finishes, it is not known whether the files were kept: given again, they are kept once.
pub async fn keep_policy_files<S: Store>(
    store: &S,
    files: &BTreeMap<String, String>,
) -> Result<PolicyNumber, Failure> {
    let (unit, number) = keep_files_in(store, store.begin().await?, files).await?;
    store.finish(unit).await?;
    Ok(number)
}

/// Keeps `files` as the next policy where they differ from the last kept, in `unit`, which its caller began and finishes, and hands it back with the number of the policy in force: theirs, or the last kept where it holds the same texts, nothing then being written here. It locks the policy first, as [`keep_policy_files`] says, or holds that lock already.
///
/// # Errors
///
/// As [`keep_policy_files`] says, but of a connection lost as the unit finishes; the unit is then dropped, and keeps nothing.
pub(crate) async fn keep_files_in<S: Store>(
    store: &S,
    unit: S::Unit,
    files: &BTreeMap<String, String>,
) -> Result<(S::Unit, PolicyNumber), Failure> {
    let unit = store.lock_policy(unit).await?;
    let (unit, last) = store.policy(unit).await?;
    if let Some(kept) = last
        && &kept.files == files
    {
        return Ok((unit, kept.number));
    }
    store.keep_policy(unit, files).await
}
