// SPDX-License-Identifier: Apache-2.0
//! What guards a repository, as a port: what the forge shows of its default branch's rules and of its workflows.

use landing_domain::guards::GuardsRead;
use wire::landing::{ForgeFailure, RepositoryName};

/// The forge, as it shows what guards a repository to whoever sets the program up. It is no part of [`Forge`](crate::Forge), which the engine reads a card's pulls through: nothing that reads a pull asks this, and a stand-in for the one says nothing of the other.
pub trait Guards: Send + Sync {
    /// Returns what the forge shows now of what guards `repository`. Each thing is asked once. What the forge does not show of it is said as not read, in its own place, and is never folded into an answer that there is none.
    ///
    /// # Errors
    ///
    /// The failure (of the forge) after which nothing is known of the repository: missing where the forge does not hold it, or does not show it or its default branch to the account that asks, which is this repository's own answer; and the forge's own failure, as [`Failed::of`](crate::Failed::of) sorts it, wherever it came, since nothing more is then asked.
    fn guards_of(
        &self,
        repository: &RepositoryName,
    ) -> impl Future<Output = Result<GuardsRead, ForgeFailure>> + Send;
}
