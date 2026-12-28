// SPDX-License-Identifier: Apache-2.0
//! The policy in force: the files that a program starts with, kept as the next policy where they differ from the last kept; and the last kept, read.

use std::collections::BTreeMap;

use board_ports::{Failure, KeptPolicy, Store};
use wire::board::PolicyNumber;
use wire::policy::Policy;

/// Returns the last policy that `store` kept, read whole, with its number.
///
/// # Errors
///
/// The store's failure; [`Failure::Corrupt`] where it keeps no policy, which the start keeps before it serves, or one that does not read.
pub(crate) async fn kept_last<S: Store>(store: &S) -> Result<(PolicyNumber, Policy), Failure> {
    let unit = store.begin().await?;
    let (unit, kept) = store.policy(unit).await?;
    drop(unit);
    read_whole(&kept.ok_or_else(none_kept)?)
}

/// Returns the failure of a store that keeps no policy.
pub(crate) fn none_kept() -> Failure {
    Failure::Corrupt(
        "The store keeps no policy, which the program keeps before it serves.".to_owned(),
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
    let unit = store.lock_policy(store.begin().await?).await?;
    let (unit, last) = store.policy(unit).await?;
    if let Some(kept) = last
        && &kept.files == files
    {
        // The unit wrote nothing, and is dropped.
        return Ok(kept.number);
    }
    let (unit, number) = store.keep_policy(unit, files).await?;
    store.finish(unit).await?;
    Ok(number)
}
