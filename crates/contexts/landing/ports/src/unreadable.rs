// SPDX-License-Identifier: Apache-2.0
//! Why the body of a delivery (of the forge) could not be read.
//!
//! A refusal names the field and never says what stood there, since a body holds what people wrote, so that a refusal may be logged whole.

use std::fmt::{self, Display, Formatter};

/// Why a delivery's body could not be read. No case holds anything of the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// The body is no JSON object.
    NoObject,
    /// The body leaves out the field at this path, or holds null there.
    Missing(&'static str),
    /// The field at this path, or an object on the way to it, is not of the form that the program reads.
    Misshapen(&'static str),
}

impl Unreadable {
    /// Returns the path of the field at fault, which is the program's own word for it and holds nothing of the body; none where the body is no JSON object.
    #[must_use]
    pub const fn field(self) -> Option<&'static str> {
        match self {
            Self::NoObject => None,
            Self::Missing(path) | Self::Misshapen(path) => Some(path),
        }
    }
}

impl Display for Unreadable {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoObject => formatter.write_str("The delivery's body is no JSON object."),
            Self::Missing(path) => write!(formatter, "The delivery's `{path}` is missing."),
            Self::Misshapen(path) => write!(
                formatter,
                "The delivery's `{path}` is not of the form that the program reads."
            ),
        }
    }
}
