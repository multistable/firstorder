// SPDX-License-Identifier: Apache-2.0
//! One field of a delivery's body, read by its path, or refused by that path, as the port's [`Unreadable`] says.

use landing_ports::Unreadable;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// Returns what was `read` of a field that a body may leave out, and none where it does.
///
/// # Errors
///
/// [`Unreadable::Misshapen`], as it was read.
pub(super) fn unless_missing<T>(read: Result<T, Unreadable>) -> Result<Option<T>, Unreadable> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(Unreadable::Missing(_)) => Ok(None),
        Err(other @ (Unreadable::NoObject | Unreadable::Misshapen(_))) => Err(other),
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
