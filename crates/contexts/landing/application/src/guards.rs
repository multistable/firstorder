// SPDX-License-Identifier: Apache-2.0
//! What is told of what guards each of several repositories.

use landing_domain::guards::guard_lines;
use landing_ports::{Failed, Guards};
use wire::landing::{BranchName, ForgeFailure, GuardLine, RepositoryName};

/// Asks `forge` what guards each of `repositories`, one after another, and returns what is told of each, in their order: its lines, or the failure (of the forge) after which nothing is known of it.
///
/// A repository that the forge does not show is that repository's own answer, and the next is asked. Once the forge itself fails, as [`Failed::of`] sorts its failure, it is asked nothing more, since it may refuse for good a program that asks on through its limit: each repository after it is answered as that one was, and so is never told as well, nor left out.
pub async fn guards(
    forge: &impl Guards,
    repositories: &[RepositoryName],
) -> Vec<Result<Vec<GuardLine>, ForgeFailure>> {
    let branch = BranchName::of_a_card();
    let mut told = Vec::with_capacity(repositories.len());
    let mut failed: Option<ForgeFailure> = None;
    for repository in repositories {
        let read = match &failed {
            Some(failure) => Err(failure.clone()),
            None => forge.guards_of(repository).await,
        };
        if let Err(failure) = &read
            && Failed::of(failure).is_some()
        {
            failed = Some(failure.clone());
        }
        told.push(read.map(|read| guard_lines(repository, &read, &branch)));
    }
    told
}
