// SPDX-License-Identifier: Apache-2.0
//! A region of AWS, read once from its text.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// A region of AWS, as `eu-west-2`: lower-case letters of ASCII, digits and `-`, one or more, so that it stands as one part of what a signature is scoped to, whose parts `/` joins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    /// The region's text, as it was read.
    text: String,
}

impl Region {
    /// Reads `text` as a region.
    ///
    /// # Errors
    ///
    /// [`NoRegion`] where `text` is empty or holds a character other than a lower-case letter of ASCII, a digit or `-`.
    pub fn read(text: &str) -> Result<Self, NoRegion> {
        let plain = text
            .chars()
            .all(|character| matches!(character, 'a'..='z' | '0'..='9' | '-'));
        if text.is_empty() || !plain {
            return Err(NoRegion);
        }
        Ok(Self {
            text: text.to_owned(),
        })
    }

    /// Returns the region's text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl Display for Region {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

/// Why a text is no region. It keeps nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRegion;

impl Display for NoRegion {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A region of AWS is lower-case letters, digits and `-`, as `eu-west-2`, and this text is none.",
        )
    }
}

impl Error for NoRegion {}
