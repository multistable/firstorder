// SPDX-License-Identifier: Apache-2.0
//! A line (of a segment): one JSON object of one member, `item`, `heartbeat` or `end`, read as this crate's own closed language.

use std::collections::HashMap;
use std::fmt::{self, Formatter};

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

use crate::Rules;

/// A line (of a segment), as a stream's lines are published: `{"item": …}`, `{"heartbeat": …}` or `{"end": {"why": …, …}}`. What a member holds is kept as it is, but for why the stream ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// `{"item": …}`: one thing that the stream carries.
    Item(Value),
    /// `{"heartbeat": …}`: the stream is alive, and has nothing new.
    Heartbeat(Value),
    /// `{"end": …}`: the stream ended, and why.
    End {
        /// Why it ended.
        why: Why,
        /// The whole of the member's object, `why` among it.
        value: Map<String, Value>,
    },
}

/// Why a stream ended, as its last line says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It reached a limit of what it may carry.
    Limit,
    /// It reached a limit of time.
    Time,
    /// What it carried is closed, and nothing more will come.
    Closed,
    /// It failed.
    Failed,
}

impl Why {
    /// Every case, in the order of the published shape.
    pub const ALL: [Self; 4] = [Self::Limit, Self::Time, Self::Closed, Self::Failed];

    /// Returns the word that a line writes for it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Time => "time",
            Self::Closed => "closed",
            Self::Failed => "failed",
        }
    }
}

/// That a text is no line (of a segment): not one JSON object of one member, `item`, `heartbeat` or `end`, or an `end` whose `why` is none of [`Why::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotALine;

impl Line {
    /// The most bytes that one line holds, its newline not counted: a mebibyte, the most that one line of a stream holds.
    pub const LONGEST: usize = 1 << 20;

    /// Reads a line from `text`. Its members' names are the closed language: a member of another name is no line, so a shape that grew a kind of line is seen, never passed over. Inside a member, what this crate does not know is kept. A name written twice in one object, the line's own or one inside it, makes no line, since one of its two values would be lost.
    ///
    /// # Errors
    ///
    /// [`NotALine`] where `text` is no line.
    pub fn read(text: &str) -> Result<Self, NotALine> {
        let members = match serde_json::from_str(text).map(|Unique(value)| value) {
            Ok(Value::Object(members)) => members,
            Ok(
                Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::String(_)
                | Value::Array(_),
            )
            | Err(_) => return Err(NotALine),
        };
        let mut members = members.into_iter();
        let (Some((name, value)), None) = (members.next(), members.next()) else {
            return Err(NotALine);
        };
        match (name.as_str(), value) {
            ("item", value) => Ok(Self::Item(value)),
            ("heartbeat", value) => Ok(Self::Heartbeat(value)),
            ("end", Value::Object(value)) => {
                let why = value.get("why").and_then(Value::as_str);
                let why = Why::ALL.into_iter().find(|one| Some(one.word()) == why);
                why.map(|why| Self::End { why, value }).ok_or(NotALine)
            }
            _ => Err(NotALine),
        }
    }

    /// Returns the line with every text in it, a member's name among them, as `rules` redact it.
    #[must_use]
    pub fn redacted(&self, rules: &Rules) -> Self {
        match self {
            Self::Item(value) => Self::Item(redacted(value, rules)),
            Self::Heartbeat(value) => Self::Heartbeat(redacted(value, rules)),
            // `why` is one of four words, which no rule matches, so the line stays an end.
            Self::End { why, value } => Self::End {
                why: *why,
                value: redacted_members(value, rules),
            },
        }
    }

    /// Returns the line as it is written: one JSON object of one member, its members in the order in which they were read, with no newline.
    #[must_use]
    pub fn written(&self) -> String {
        let (name, value) = match self {
            Self::Item(value) => ("item", value.clone()),
            Self::Heartbeat(value) => ("heartbeat", value.clone()),
            Self::End { why: _, value } => ("end", Value::Object(value.clone())),
        };
        let mut line = Map::new();
        line.insert(name.to_owned(), value);
        Value::Object(line).to_string()
    }
}

/// Returns `value` with every text in it redacted by `rules`.
fn redacted(value: &Value, rules: &Rules) -> Value {
    match value {
        Value::String(text) => Value::String(rules.redact(text).into_owned()),
        Value::Array(items) => {
            Value::Array(items.iter().map(|item| redacted(item, rules)).collect())
        }
        Value::Object(members) => Value::Object(redacted_members(members, rules)),
        Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
    }
}

/// Returns `members` with each name and each value redacted by `rules`, in their order. A name that an earlier member's took already, as two names that redact alike do, is followed by a space and the first number from 2 that no earlier member's is, so that no member is lost. Each such name keeps the number from which its next free one is looked for, and a number once passed is never tried again, so the time grows with the members and not with their square.
fn redacted_members(members: &Map<String, Value>, rules: &Rules) -> Map<String, Value> {
    let mut redacted_members = Map::new();
    let mut next_numbers: HashMap<String, u64> = HashMap::new();
    for (name, value) in members {
        let name = rules.redact(name).into_owned();
        let numbered = if redacted_members.contains_key(&name) {
            let number = next_numbers.entry(name.clone()).or_insert(2);
            loop {
                let numbered = format!("{name} {number}");
                *number += 1;
                if !redacted_members.contains_key(&numbered) {
                    break numbered;
                }
            }
        } else {
            name
        };
        redacted_members.insert(numbered, redacted(value, rules));
    }
    redacted_members
}

/// A JSON value read so that no object in it writes a name twice.
struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueValue).map(Unique)
    }
}

/// Reads a JSON value as `serde_json` does, refusing an object that writes a name twice.
struct UniqueValue;

impl<'de> Visitor<'de> for UniqueValue {
    type Value = Value;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value whose objects write each name once")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut read = Vec::new();
        while let Some(Unique(item)) = items.next_element()? {
            read.push(item);
        }
        Ok(Value::Array(read))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Value, A::Error> {
        let mut read = Map::new();
        while let Some(name) = members.next_key::<String>()? {
            let Unique(value) = members.next_value()?;
            if read.contains_key(&name) {
                return Err(de::Error::custom("a name written twice in one object"));
            }
            read.insert(name, value);
        }
        Ok(Value::Object(read))
    }
}
