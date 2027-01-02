// SPDX-License-Identifier: Apache-2.0
//! Whether an installation covers a repository: what the forge is asked of it by, what it says of one that is covered, and whether that is the one that was asked for.

use wire::landing::{BranchName, RepositoryName};

use crate::RepositoryId;

/// A repository, as the forge is asked whether an installation covers it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AskedRepository {
    /// By its name, its owner's first.
    Named(RepositoryName),
    /// By its number, whatever its name is now.
    Numbered(RepositoryId),
}

/// A covered repository, as the forge says it when it is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoveredRepository {
    /// Its number, by which it is the same one under another name.
    pub id: RepositoryId,
    /// Its name as it is now, its owner's first.
    pub name: RepositoryName,
    /// Its default branch.
    pub default_branch: BranchName,
    /// Whether the forge shows it only to whom its owner lets see it.
    pub private: bool,
}

impl AskedRepository {
    /// Returns what the forge is asked of the repository named `name` by: its number, where `kept` is one, and its name only where none is kept. By its name alone, one that was renamed would read as not covered, and another that took its old name would pass for it.
    #[must_use]
    pub fn of(name: RepositoryName, kept: Option<RepositoryId>) -> Self {
        kept.map_or(Self::Named(name), Self::Numbered)
    }

    /// Returns whether `repository` is the one that was asked for: the one of that number, whatever its name and its owner are now; or the one of that name and that owner, whatever the case of the letters, as the forge tells no two names apart by it.
    #[must_use]
    pub fn is(&self, repository: &CoveredRepository) -> bool {
        match self {
            Self::Named(name) => name.as_str().eq_ignore_ascii_case(repository.name.as_str()),
            Self::Numbered(id) => *id == repository.id,
        }
    }
}
