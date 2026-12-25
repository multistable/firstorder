// SPDX-License-Identifier: Apache-2.0
//! Why a store of objects did not do what it was asked.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Why a store did not do what it was asked: one case, since no caller yet does otherwise for one cause than for another. A key that holds no object, and a create that finds the key taken, are answers and never this. It keeps what the store said, for a person who asks why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// What the store, or the object-store library under it, said of it.
    words: String,
}

impl Failure {
    /// Returns the failure of the library's `error`.
    pub(crate) fn of(error: &object_store::Error) -> Self {
        Self {
            words: error.to_string(),
        }
    }

    /// Returns a failure that the store itself finds, in its own `words`.
    pub(crate) fn said(words: String) -> Self {
        Self { words }
    }

    /// Returns what the store said of it.
    #[must_use]
    pub fn words(&self) -> &str {
        &self.words
    }
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "The store of objects failed: {}", self.words)
    }
}

impl Error for Failure {}
