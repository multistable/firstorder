// SPDX-License-Identifier: Apache-2.0
//! The class of a refusal, and the exit status, the HTTP status and whether to retry that follow from it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::open::Grows;

/// The class of a refusal: the group of codes that a caller treats alike, from a set that may grow. The exit status, the HTTP status and whether to retry follow from it. A reader that meets a class that it does not know keeps it as it came, as a case of its own, never as a known class: the command line exits 1 for it, as for a bug, and retries only where `retryable` says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    /// What was named does not exist.
    NotFound,
    /// What was asked does not fit what stands now: a card as it stands, a key already given, an address that another program holds, or the same act, which may have been kept already, since its answer was lost.
    Conflict,
    /// The caller may not ask this.
    Forbidden,
    /// The caller is not signed in.
    Unauthenticated,
    /// What was given, or what the command was given to examine, does not hold: it is malformed, or it breaks a rule that it must keep.
    Invalid,
    /// The program cannot answer now, and may later.
    Transient,
    /// The program failed.
    Bug,
    /// The command line is wrong, as the program, or a server that the line names, says; run again unchanged, it fails again.
    Usage,
}

impl Grows for Class {}

impl Class {
    /// Returns the status that the program exits with.
    #[must_use]
    pub const fn exit(self) -> u8 {
        match self {
            Self::Bug => 1,
            Self::Usage => 2,
            Self::NotFound => 3,
            Self::Conflict | Self::Forbidden => 4,
            Self::Unauthenticated => 5,
            Self::Invalid => 6,
            Self::Transient => 7,
        }
    }

    /// Returns the HTTP status that a server answers with. `usage`'s, 400, is a wrong command line's, which no endpoint answers: a wrong request that HTTP carries is `bad_request`, of the class of invalid requests.
    #[must_use]
    pub const fn status(self) -> u16 {
        match self {
            Self::NotFound => 404,
            Self::Conflict => 409,
            Self::Forbidden => 403,
            Self::Unauthenticated => 401,
            Self::Invalid => 422,
            Self::Transient => 503,
            Self::Bug => 500,
            Self::Usage => 400,
        }
    }

    /// Returns whether the same command, run again unchanged, may succeed.
    #[must_use]
    pub const fn retryable(self) -> bool {
        match self {
            Self::Transient => true,
            Self::NotFound
            | Self::Conflict
            | Self::Forbidden
            | Self::Unauthenticated
            | Self::Invalid
            | Self::Bug
            | Self::Usage => false,
        }
    }
}
