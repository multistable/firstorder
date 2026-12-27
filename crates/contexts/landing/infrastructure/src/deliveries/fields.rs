// SPDX-License-Identifier: Apache-2.0
//! One field of a delivery's body, read by its path, or refused by that path.
//!
//! A refusal names the field and never says what stood there, since a body holds what people wrote, so that a refusal may be logged whole.

use std::fmt::{self, Display, Formatter};

use serde::de::DeserializeOwned;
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

    /// Returns whether the body holds anything but null at `path`.
    pub(super) fn hold(&self, path: &'static str) -> bool {
        self.at(path).is_ok()
    }

    /// Returns what stands at `path`, read as a `T`. Why it could not be read is not said, since a type's own refusal may quote the text.
    ///
    /// # Errors
    ///
    /// [`Unreadable::Missing`] and [`Unreadable::Misshapen`], each with `path`.
    pub(super) fn value<T: DeserializeOwned>(&self, path: &'static str) -> Result<T, Unreadable> {
        T::deserialize(self.at(path)?).map_err(|_| Unreadable::Misshapen(path))
    }

    /// Returns the text at `path`, as it is written.
    ///
    /// # Errors
    ///
    /// [`Unreadable::Missing`] and [`Unreadable::Misshapen`], each with `path`.
    pub(super) fn text(&self, path: &'static str) -> Result<&str, Unreadable> {
        self.at(path)?.as_str().ok_or(Unreadable::Misshapen(path))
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
