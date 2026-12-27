// SPDX-License-Identifier: Apache-2.0
//! JSON in its canonical form, that of RFC 8785: a value has one text, whatever the order of its names, the space between its parts and the escapes that it was written with. Of numbers, whole ones alone have a form here, each one that every reader of JSON holds exactly.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use wire::board::GREATEST_EXACT;

/// A JSON value that has a canonical form, which its [`Display`] writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Canonical {
    /// Null.
    Null,
    /// True or false.
    Bool(bool),
    /// A whole number, made by [`Self::whole`] alone.
    Whole(i64),
    /// A text.
    Text(String),
    /// A list, in its own order.
    List(Vec<Self>),
    /// An object, in the order of its names.
    Object(BTreeMap<Name, Self>),
}

impl Canonical {
    /// Returns the whole number `number`; none where it is further from 0 than [`GREATEST_EXACT`], since a reader that keeps a number as a double would round it.
    pub(super) fn whole(number: i64) -> Option<Self> {
        (number.unsigned_abs() <= GREATEST_EXACT).then_some(Self::Whole(number))
    }
}

impl Display for Canonical {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => formatter.write_str("null"),
            Self::Bool(value) => write!(formatter, "{value}"),
            Self::Whole(number) => write!(formatter, "{number}"),
            Self::Text(text) => quoted(text, formatter),
            Self::List(items) => {
                formatter.write_str("[")?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(",")?;
                    }
                    write!(formatter, "{item}")?;
                }
                formatter.write_str("]")
            }
            Self::Object(members) => {
                formatter.write_str("{")?;
                for (index, (Name(name), value)) in members.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(",")?;
                    }
                    quoted(name, formatter)?;
                    write!(formatter, ":{value}")?;
                }
                formatter.write_str("}")
            }
        }
    }
}

/// Writes `text` as JSON does, as `serde_json` writes it: the escapes that it chooses, the short one of a control character that has one, `\u00` and two lower-case digits for any other, and none for the rest, are those of RFC 8785.
fn quoted(text: &str, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", serde_json::Value::from(text))
}

/// A name of an object, ordered as RFC 8785 orders names: by their UTF-16 code units, and so not by their bytes, which order otherwise a character past U+FFFF and one from U+E000 to U+FFFF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Name(pub(super) String);

impl Ord for Name {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.encode_utf16().cmp(other.0.encode_utf16())
    }
}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<'de> Deserialize<'de> for Canonical {
    /// Reads a value, and fails on one that has no canonical form: a number that is not whole, or is written as one that may not be, with a point, an exponent or as `-0`; one past the bound of [`Self::whole`]; and an object that writes a name twice.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Reading)
    }
}

/// Reads a [`Canonical`]. It has no case for a fraction, which serde therefore refuses.
struct Reading;

impl<'de> Visitor<'de> for Reading {
    type Value = Canonical;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value of whole numbers whose objects write each name once")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Canonical, E> {
        Ok(Canonical::Null)
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Canonical, E> {
        Ok(Canonical::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Canonical, E> {
        Canonical::whole(value).ok_or_else(|| E::custom("a number past those held exactly"))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Canonical, E> {
        self.visit_i64(i64::try_from(value).unwrap_or(i64::MAX))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Canonical, E> {
        Ok(Canonical::Text(value.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Canonical, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element()? {
            list.push(item);
        }
        Ok(Canonical::List(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Canonical, A::Error> {
        let mut object = BTreeMap::new();
        while let Some((name, value)) = members.next_entry()? {
            if object.insert(Name(name), value).is_some() {
                return Err(de::Error::custom("a name written twice in one object"));
            }
        }
        Ok(Canonical::Object(object))
    }
}
