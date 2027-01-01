// SPDX-License-Identifier: Apache-2.0
//! The repositories that a forge token opens, by the forge's numbers: one at the least, so that no token is asked for that names none and would open every one that its installation covers.

use std::collections::BTreeSet;

/// A repository, by the number that the forge gives it, which it keeps when it is renamed, and which is no other's when another takes its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepositoryId(u64);

impl RepositoryId {
    /// Returns the repository that the forge numbers `number`.
    #[must_use]
    pub const fn numbered(number: u64) -> Self {
        Self(number)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The repositories that a forge token opens: each once, one at the least and [`TokenRepositories::MOST`] at the most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenRepositories(BTreeSet<RepositoryId>);

/// Why repositories are none that a forge token may be asked for with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotRepositories {
    /// There is none: the forge would open every one that the installation covers.
    Empty,
    /// There are more than [`TokenRepositories::MOST`].
    TooMany,
}

impl TokenRepositories {
    /// How many repositories one token opens at the most, which is the most that the forge takes in one question.
    pub const MOST: usize = 500;

    /// Returns `repositories`, each once.
    ///
    /// # Errors
    ///
    /// [`NotRepositories`] where there is none, or where there are more than [`TokenRepositories::MOST`].
    pub fn of(
        repositories: impl IntoIterator<Item = RepositoryId>,
    ) -> Result<Self, NotRepositories> {
        let repositories: BTreeSet<RepositoryId> = repositories.into_iter().collect();
        if repositories.is_empty() {
            Err(NotRepositories::Empty)
        } else if repositories.len() > Self::MOST {
            Err(NotRepositories::TooMany)
        } else {
            Ok(Self(repositories))
        }
    }

    /// Returns each repository, from the lowest number.
    pub fn each(&self) -> impl Iterator<Item = RepositoryId> + '_ {
        self.0.iter().copied()
    }
}
