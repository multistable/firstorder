// SPDX-License-Identifier: Apache-2.0
//! A forge token (of an installation), as a secret that no form writes.

use std::fmt::{self, Debug, Formatter};

use wire::Time;

/// A forge token (of an installation): its text, which opens what it was asked for, and when it ends.
///
/// It is a secret: it has no `Display`, its `Debug` writes when it ends and nothing of its text, and [`ForgeToken::reveal`] alone gives that.
#[derive(Clone, PartialEq, Eq)]
pub struct ForgeToken {
    /// Its text.
    text: String,
    /// When it ends.
    ends: Time,
}

impl ForgeToken {
    /// Returns the token whose text is `text` and which ends at `ends`, or none where `text` is empty or holds anything but the visible characters of ASCII, a space and a line's end among it, so that it stands whole in a header and on a line. The forge gives tokens of more than one form, so nothing is asked of its length or of how it begins.
    #[must_use]
    pub fn read(text: String, ends: Time) -> Option<Self> {
        let visible = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic());
        visible.then_some(Self { text, ends })
    }

    /// Returns the token's text: the one way out of a secret, so that a reader finds each place that hands it on.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.text
    }

    /// Returns when it ends, as the forge said.
    #[must_use]
    pub const fn ends(&self) -> Time {
        self.ends
    }
}

impl Debug for ForgeToken {
    /// Writes when it ends, and nothing of its text.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "ForgeToken {{ ends: {}, .. }}", self.ends)
    }
}
