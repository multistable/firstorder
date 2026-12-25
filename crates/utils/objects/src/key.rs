// SPDX-License-Identifier: Apache-2.0
//! The key (of an object), read once from its text and never encoded.

use std::fmt::{self, Display, Formatter};

use object_store::path::Path;

/// The name under which a store keeps one object: segments joined by `/`, each of lower-case letters, digits, `-`, `_` and `.`, and never `.` or `..` alone, 240 bytes at most, and 1024 bytes in all.
///
/// A key is read as it is written and never encoded, so that it is the same text in memory, in a folder and in a bucket, and keys sort alike in each. So it holds no character that a store would encode or read in its own way: no capital, which a folder of a file system that ignores case would take for its lower case; no `#`, by which a folder marks the files of a write in flight; no space, `%` or control. And no segment of it climbs out of where a store keeps its objects. The bounds are a file name's, with room for the mark of a write in flight, and a bucket's longest key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(String);

impl Key {
    /// The longest key, in bytes.
    pub const LONGEST: usize = 1024;

    /// The longest segment of a key, in bytes: a file name's 255, less what a folder adds to a file's name while it writes it, before it moves it into place.
    pub const LONGEST_SEGMENT: usize = 240;

    /// Reads a key from `text`.
    ///
    /// # Errors
    ///
    /// [`NoKey`] where `text` is not segments joined by `/`, each of lower-case letters, digits, `-`, `_` and `.`, neither `.` nor `..`, and 240 bytes at most, 1024 bytes in all.
    pub fn read(text: &str) -> Result<Self, NoKey> {
        let segments = text.split('/').all(|segment| {
            let allowed = segment.bytes().all(|byte| {
                byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || matches!(byte, b'-' | b'_' | b'.')
            });
            allowed
                && !segment.is_empty()
                && segment.len() <= Self::LONGEST_SEGMENT
                && segment != "."
                && segment != ".."
        });
        if !(segments && text.len() <= Self::LONGEST) {
            return Err(NoKey);
        }
        Ok(Self(text.to_owned()))
    }

    /// Returns the key as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the key as the object-store library names a location: the same text, since a key holds nothing that the library encodes.
    pub(crate) fn location(&self) -> Path {
        Path::from_iter(self.0.split('/'))
    }
}

impl Display for Key {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a text is not read as a [`Key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoKey;

impl Display for NoKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A key is segments joined by `/`, each of lower-case letters, digits, `-`, `_` and `.`, neither `.` nor `..`, and 240 bytes at most, 1024 bytes in all.",
        )
    }
}

impl std::error::Error for NoKey {}
