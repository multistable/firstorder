// SPDX-License-Identifier: Apache-2.0
//! A file on a card: the event and the command that attach one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{FileId, GREATEST_EXACT};
use crate::sample::Sample;

/// The payload of `file.attached`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FileAttached {
    /// The file's id.
    pub file: FileId,
    /// Its name.
    pub name: String,
    /// Its media type, as `text/plain`.
    pub media_type: String,
    /// Its size, in bytes.
    pub bytes: Bytes,
    /// The SHA-256 of its content, in hexadecimal.
    pub sha256: String,
}

/// A size in bytes, from 0 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "u64")]
pub struct Bytes(#[schemars(range(max = 9_007_199_254_740_991_u64))] u64);

impl Bytes {
    /// Returns the size of `n` bytes, which is none past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(n: u64) -> Option<Self> {
        if n > GREATEST_EXACT {
            return None;
        }
        Some(Self(n))
    }

    /// Returns how many bytes the size is.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl TryFrom<u64> for Bytes {
    type Error = String;

    /// Reads a size, which is at most [`GREATEST_EXACT`] bytes.
    fn try_from(n: u64) -> Result<Self, String> {
        Self::new(n)
            .ok_or_else(|| format!("{n} is no size: a size is at most {GREATEST_EXACT} bytes."))
    }
}

/// What `attach` takes: a file that the caller sent before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Attach {
    /// The file.
    pub file: FileId,
}

impl Sample for FileAttached {
    fn samples() -> Vec<Self> {
        vec![Self {
            file: FileId::numbered(41),
            name: "export.ndjson".to_owned(),
            media_type: "application/x-ndjson".to_owned(),
            bytes: Bytes(0),
            sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned(),
        }]
    }
}

impl Sample for Attach {
    fn samples() -> Vec<Self> {
        vec![Self {
            file: FileId::numbered(41),
        }]
    }
}
