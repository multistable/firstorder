// SPDX-License-Identifier: Apache-2.0
//! One field of a delivery's body, read by its path, or refused by that path.
//!
//! A refusal names the field and never says what stood there, since a body holds what people wrote, so that a refusal may be logged whole.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use serde_json::{Map, Value};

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

/// A delivery's body, parsed once. It has no `Debug`, so that nothing prints it.
pub(super) struct Fields(Value);

impl Fields {
    /// Parses `body`, which is one JSON object.
    ///
    /// # Errors
    ///
    /// [`Unreadable::NoObject`] where it is anything else.
    pub(super) fn parse(body: &[u8]) -> Result<Self, Unreadable> {
        serde_json::from_slice::<Map<String, Value>>(body)
            .map(|fields| Self(Value::Object(fields)))
            .map_err(|_| Unreadable::NoObject)
    }

    /// Returns whether the body holds anything but null as its own field `name`.
    pub(super) fn hold(&self, name: &str) -> bool {
        self.0.get(name).is_some_and(|value| !value.is_null())
    }

    /// Returns the whole number at `path`, from 0.
    ///
    /// # Errors
    ///
    /// [`Unreadable::Missing`] and [`Unreadable::Misshapen`], each with `path`.
    pub(super) fn number(&self, path: &'static str) -> Result<u64, Unreadable> {
        self.at(path)?.as_u64().ok_or(Unreadable::Misshapen(path))
    }

    /// Returns the text at `path`, read as a `T`.
    ///
    /// # Errors
    ///
    /// [`Unreadable::Missing`] and [`Unreadable::Misshapen`], each with `path`.
    pub(super) fn text<T: FromStr>(&self, path: &'static str) -> Result<T, Unreadable> {
        self.at(path)?
            .as_str()
            .and_then(|text| text.parse().ok())
            .ok_or(Unreadable::Misshapen(path))
    }

    /// Returns what stands at `path`, the names of the fields from the body's own down, parted by `.`.
    fn at(&self, path: &'static str) -> Result<&Value, Unreadable> {
        let mut value = &self.0;
        for name in path.split('.') {
            value = value
                .as_object()
                .ok_or(Unreadable::Misshapen(path))?
                .get(name)
                .filter(|value| !value.is_null())
                .ok_or(Unreadable::Missing(path))?;
        }
        Ok(value)
    }
}
