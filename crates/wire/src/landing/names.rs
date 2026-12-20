// SPDX-License-Identifier: Apache-2.0
//! The names by which landing's shapes refer to the forge's things: a repository, a pull, a branch, an account and a named status.
//!
//! Each is a type of its own, read from text by one function, which refuses a malformed one, so that a branch is never passed for a login.

use std::fmt::{self, Display, Formatter};
use std::num::NonZeroU32;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::board::name;
use crate::{Code, Refusal};

name!(
    /// A branch of a repository, by its name.
    BranchName,
    "branch's name"
);
name!(
    /// An account of the forge, by its login.
    Login,
    "login"
);
name!(
    /// A named status, by its name: what the forge calls a check, or a commit's status.
    StatusName,
    "status's name"
);

/// A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RepositoryName(String);

impl RepositoryName {
    /// Returns the name `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RepositoryName {
    type Error = Refusal;

    /// Reads `owner/name`, and refuses any other form.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let whole = text
            .split_once('/')
            .is_some_and(|(owner, name)| !owner.is_empty() && !name.is_empty())
            && text.matches('/').count() == 1
            && !text.chars().any(char::is_whitespace);
        if !whole {
            return Err(Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no repository's name: a repository is named `owner/name`, two parts with no space."
                ),
            ));
        }
        Ok(Self(text))
    }
}

impl From<RepositoryName> for String {
    fn from(name: RepositoryName) -> Self {
        name.0
    }
}

impl FromStr for RepositoryName {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for RepositoryName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A pull's number in its repository, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PullNumber(NonZeroU32);

impl PullNumber {
    /// Returns the number `n`, for the samples; 1 where `n` is 0.
    pub(crate) const fn numbered(n: u32) -> Self {
        match NonZeroU32::new(n) {
            Some(number) => Self(number),
            None => Self(NonZeroU32::MIN),
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

impl From<NonZeroU32> for PullNumber {
    fn from(number: NonZeroU32) -> Self {
        Self(number)
    }
}

impl Display for PullNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

/// A pull, by its repository and its number there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PullRef {
    /// Its repository.
    pub repository: RepositoryName,
    /// Its number in that repository.
    pub number: PullNumber,
}

impl Display for PullRef {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}#{}", self.repository, self.number)
    }
}
