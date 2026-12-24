// SPDX-License-Identifier: Apache-2.0
//! A key that a database is bound to, which this crate splices into a statement.

use std::fmt::{self, Display, Formatter};

/// What a [`Bound`](crate::Bound) database's transactions set as their first statement, and what the row rule of each table that carries a key compares its rows with: a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most. This crate splices it into a statement, since `SET` takes no parameter, so it holds no character that a statement could read as anything but the key: no quote, no space, no backslash.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(String);

impl Key {
    /// The longest key: Postgres's longest name.
    pub const LONGEST: usize = 63;

    /// Reads a key from `text`.
    ///
    /// # Errors
    ///
    /// [`NoKey`] where `text` is not a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most.
    pub fn read(text: &str) -> Result<Self, NoKey> {
        let mut characters = text.chars();
        let first = characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase());
        let rest = characters
            .all(|later| later.is_ascii_lowercase() || later.is_ascii_digit() || later == '-');
        if !(first && rest && text.len() <= Self::LONGEST) {
            return Err(NoKey);
        }
        Ok(Self(text.to_owned()))
    }

    /// Returns the key `test`, which [`TestDatabase::key`](crate::TestDatabase::key) gives every test.
    pub(crate) fn of_tests() -> Self {
        Self("test".to_owned())
    }

    /// Returns the key as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for Key {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a text is not read as a [`Key`]: it is not a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoKey;

impl Display for NoKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A key is a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most.",
        )
    }
}

impl std::error::Error for NoKey {}
