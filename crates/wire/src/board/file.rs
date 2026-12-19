// SPDX-License-Identifier: Apache-2.0
//! A file on a card: the event and the command that attach one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::FileId;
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
    pub bytes: u64,
    /// The SHA-256 of its content, in hexadecimal.
    pub sha256: String,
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
            bytes: 0,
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
