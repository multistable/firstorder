// SPDX-License-Identifier: Apache-2.0
//! The names (of a seal): where its manifest is written, from its caller's name and its rules' digest alone, and where its transcript and its index are, from the digests that its manifest holds.

use crate::{Digest, Manifest};

/// The names (of a seal): under its caller's name, `/`, its rules' digest and `/`, its manifest at `manifest.json`, and its transcript and its index each at a name that holds its own digest, `transcript-` or `index-` and the digest, then `.jsonl.zst` or `.json`. So a session has one seal under each set of rules, a seal under new rules stands beside the old, and a name of a transcript or an index holds the same bytes whoever writes it: the manifest alone says which of them are the seal's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// What every name of the seal begins with: its caller's name, its rules' digest, and a `/` after each.
    prefix: String,
}

impl Names {
    /// Returns the names of the seal that its caller names `name`, under the rules whose digest is `rules`. The name is the caller's, and is taken as it is: a caller that writes the seal to a store gives a name that the store can keep, and the digest's lower-case hexadecimal is one that any store can.
    #[must_use]
    pub fn of(name: &str, rules: &Digest) -> Self {
        Self {
            prefix: format!("{name}/{rules}/"),
        }
    }

    /// Returns what every name of the seal begins with, which a listing of the seal's names is asked for.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Returns its manifest's name.
    #[must_use]
    pub fn manifest(&self) -> String {
        format!("{}manifest.json", self.prefix)
    }

    /// Returns the name of the transcript that `manifest` names: one that holds the transcript's digest.
    #[must_use]
    pub fn transcript(&self, manifest: &Manifest) -> String {
        format!(
            "{}transcript-{}.jsonl.zst",
            self.prefix,
            manifest.transcript()
        )
    }

    /// Returns the name of the index that `manifest` names: one that holds the index's digest.
    #[must_use]
    pub fn index(&self, manifest: &Manifest) -> String {
        format!("{}index-{}.json", self.prefix, manifest.index())
    }
}
