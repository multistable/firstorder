// SPDX-License-Identifier: Apache-2.0
//! The default policy: the policy that the program carries, as the files of a folder that a person would write, each kept in the program as its text.
//!
//! It holds one board, `main`, with the prefix `FO`; no person; and the tags [`PAUSED`] and [`QUARANTINED`], each with a hold of turns. A pause puts the first on a card and a resume takes it off, whatever its `set_by` says, and only an engineer sets the second. A file that the default comes to hold is one more entry of its list, beside the file's own text in `default/`.

use std::collections::BTreeMap;

use crate::policy::PolicyFile;

/// The id of the tag that the policy's check asks every policy to declare, with a hold of turns that no kind of session sets.
pub const PAUSED: &str = "paused";

/// The id of the tag that puts a card in quarantine, which the policy's check asks every policy to declare too, with a hold of turns and no setter.
pub const QUARANTINED: &str = "quarantined";

/// The default policy's files, each with its text, in the order of [`PolicyFile::ALL`].
const FILES: &[(PolicyFile, &str)] = &[
    (PolicyFile::Board, include_str!("default/board.toml")),
    (PolicyFile::People, include_str!("default/people.toml")),
    (PolicyFile::Tags, include_str!("default/tags.toml")),
];

/// Returns the default policy's files, each text under its file's name, as [`Policy::read`](crate::policy::Policy::read) takes them.
#[must_use]
pub fn default_policy() -> BTreeMap<String, String> {
    FILES
        .iter()
        .map(|(file, text)| (file.name().to_owned(), (*text).to_owned()))
        .collect()
}
