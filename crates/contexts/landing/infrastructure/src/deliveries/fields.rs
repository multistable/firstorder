// SPDX-License-Identifier: Apache-2.0
//! One field of a delivery's body, read by its path, or refused by that path, as the port's [`Unreadable`] says.

#[cfg(test)]
mod tests;

use std::fmt::{self, Formatter};

use landing_ports::Unreadable;
use serde::de::{DeserializeOwned, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

/// The path of each field that the program reads of a body, of any event. Every other field, a body's own or one within another, is passed over as it is read, so that nothing of it is held: a push's `commits` and a deployment's `payload` are as long as whoever made them likes. A field that an event comes to be read from is named here too, or it reads as missing.
const READ: [&str; 25] = [
    "action",
    "after",
    "before",
    "check_run.conclusion",
    "check_run.head_sha",
    "check_run.name",
    "check_run.status",
    "context",
    "deployment.environment",
    "deployment.sha",
    "deployment_status.state",
    "installation.id",
    "issue.number",
    "issue.pull_request",
    "pull_request.head.sha",
    "pull_request.merged",
    "pull_request.number",
    "ref",
    "repositories_added",
    "repositories_removed",
    "repository.full_name",
    "sender.login",
    "sender.type",
    "sha",
    "state",
];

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

/// A delivery's body, parsed once: the fields that [`READ`] leads to. It has no `Debug`, so that nothing prints it.
pub(super) struct Fields(Value);

impl Fields {
    /// Parses `body`, which is one JSON object. A field that is passed over is still JSON, and no more is asked of it.
    ///
    /// # Errors
    ///
    /// [`Unreadable::NoObject`] where it is anything else.
    pub(super) fn parse(body: &[u8]) -> Result<Self, Unreadable> {
        serde_json::from_slice(body).map_err(|_| Unreadable::NoObject)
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

impl<'de> Deserialize<'de> for Fields {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer
            .deserialize_map(Keeping(READ.to_vec()))
            .map(Self)
    }
}

/// Reads one value, and keeps of an object the fields that these paths lead to from it. What is no object is kept as such, so that a field that is looked for in it is refused by its path: of a list, that it is one, and of anything else, what it is.
struct Keeping(Vec<&'static str>);

impl<'de> DeserializeSeed<'de> for Keeping {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Keeping {
    type Value = Value;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object")
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Value, A::Error> {
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Value::Array(Vec::new()))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Value, A::Error> {
        let mut kept = Map::new();
        while let Some(name) = object.next_key::<String>()? {
            let from_here = self.0.iter().filter_map(|path| {
                let (first, rest) = path.split_once('.').unwrap_or((path, ""));
                (first == name).then_some(rest)
            });
            let from_here = from_here.collect::<Vec<_>>();
            let value = match from_here.as_slice() {
                [] => {
                    object.next_value::<IgnoredAny>()?;
                    continue;
                }
                [""] => object.next_value()?,
                _ => object.next_value_seed(Keeping(from_here))?,
            };
            kept.insert(name, value);
        }
        Ok(Value::Object(kept))
    }
}
