// SPDX-License-Identifier: Apache-2.0
//! The names (of a seal): where its transcript, its index and its manifest are written, from its caller's name and its rules' digest alone.

use crate::Digest;

/// The names under which one seal's transcript, index and manifest are written: its caller's name, `/`, its rules' digest, `/`, and `transcript.jsonl.zst`, `index.json` or `manifest.json`. So a session has one seal under each set of rules, and a seal under new rules stands beside the old.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// Its transcript's.
    transcript: String,
    /// Its index's.
    index: String,
    /// Its manifest's.
    manifest: String,
}

impl Names {
    /// Returns the names of the seal that its caller names `name`, under the rules whose digest is `rules`. The name is the caller's, and is taken as it is: a caller that writes the seal to a store gives a name that the store can keep, and the digest's lower-case hexadecimal is one that any store can.
    #[must_use]
    pub fn of(name: &str, rules: &Digest) -> Self {
        let named = |last: &str| format!("{name}/{rules}/{last}");
        Self {
            transcript: named("transcript.jsonl.zst"),
            index: named("index.json"),
            manifest: named("manifest.json"),
        }
    }

    /// Returns its transcript's name.
    #[must_use]
    pub fn transcript(&self) -> &str {
        &self.transcript
    }

    /// Returns its index's name.
    #[must_use]
    pub fn index(&self) -> &str {
        &self.index
    }

    /// Returns its manifest's name.
    #[must_use]
    pub fn manifest(&self) -> &str {
        &self.manifest
    }
}
