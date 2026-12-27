// SPDX-License-Identifier: Apache-2.0
//! The policy in force: the files that a program starts with, kept as the next policy where they differ from the last kept; and the last kept, read.

use std::collections::BTreeMap;

use board_ports::{Failure, Store};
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
    let Some(kept) = kept else {
        return Err(Failure::Corrupt(
            "The store keeps no policy, which the program keeps before it serves.".to_owned(),
        ));
    };
    let policy = Policy::read(&kept.files).map_err(|refusal| {
        Failure::Corrupt(format!(
            "The policy kept last, number {}, does not read: {refusal}",
            kept.number.get()
        ))
    })?;
    Ok((kept.number, policy))
}

/// Keeps `files`, each policy file's text under its file's name, as the next policy where they differ from the last kept, in a unit of its own, and returns the number of the policy in force: theirs, or the last kept where it holds the same texts. A unit that another unit beat to keeping a policy runs once more: it compares the files with the policy that the other kept, answers the other's where they are the same, and else keeps them after it and answers their own.
///
/// # Errors
///
/// [`Failure::Misused`] for files that do not read as a policy; [`Failure::Corrupt`] where the last policy kept does not read; [`Failure::Raced`] where another unit kept a policy first a second time; and [`Failure::Busy`] or [`Failure::Lost`] as anywhere. After a connection lost as the unit finishes, it is not known whether the files were kept: given again, they are kept once.
pub async fn keep_policy_files<S: Store>(
    store: &S,
    files: &BTreeMap<String, String>,
) -> Result<PolicyNumber, Failure> {
    match once(store, files).await {
        Err(Failure::Raced) => once(store, files).await,
        first @ (Ok(_)
        | Err(Failure::Busy | Failure::Lost | Failure::Misused(_) | Failure::Corrupt(_))) => first,
    }
}

/// Runs [`keep_policy_files`] in one unit of `store`, once.
async fn once<S: Store>(
    store: &S,
    files: &BTreeMap<String, String>,
) -> Result<PolicyNumber, Failure> {
    let unit = store.begin().await?;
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
