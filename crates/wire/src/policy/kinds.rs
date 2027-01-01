// SPDX-License-Identifier: Apache-2.0
//! The file `kinds.toml`: what the policy says of each kind of session, which is, yet, what it may read.
//!
//! The file may be absent, and so may each table and each key of it: what the policy does not say of a kind is its type's default, the one place in the code that sets it. What a kind may read is access's to say, and law 68 of `docs/spec/access.md` states it, each default, and why a build's is bounded.

use std::fmt::{self, Formatter};
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::access::{Classification, Kind};
use crate::sample::Sample;

/// The file `kinds.toml`: what the policy says of each kind of session. It is made by its reading and its default alone, so that no value of it lets a build read confidential data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kinds {
    /// What it says of each kind. Absent where it says nothing of either.
    #[serde(deserialize_with = "table")]
    kind: EachKind,
}

impl Kinds {
    /// Returns the most restricted data that a session of the kind `kind` may read.
    #[must_use]
    pub const fn may_read(self, kind: Kind) -> Classification {
        match kind {
            Kind::Build => self.kind.build.may_read,
            Kind::Investigate => self.kind.investigate.may_read,
        }
    }
}

/// What the policy says of each kind of session, each in a table of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct EachKind {
    /// What it says of a build. Absent where that is the program's own.
    #[serde(deserialize_with = "table")]
    build: Build,
    /// What it says of an investigation. Absent where that is the program's own.
    #[serde(deserialize_with = "table")]
    investigate: Investigate,
}

/// What the policy says of a build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Build {
    /// The most restricted data that it may read, which is never above internal. Absent where it is the program's own.
    #[serde(deserialize_with = "for_a_build")]
    may_read: Classification,
}

impl Default for Build {
    /// Returns that a build may read internal data: the most that what changes code may.
    fn default() -> Self {
        Self {
            may_read: Classification::Internal,
        }
    }
}

/// What the policy says of an investigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Investigate {
    /// The most restricted data that it may read. Absent where it is the program's own.
    may_read: Classification,
}

impl Default for Investigate {
    /// Returns that an investigation may read restricted data, so that its words are held until the policy says that it reads less.
    fn default() -> Self {
        Self {
            may_read: Classification::Restricted,
        }
    }
}

/// Reads what a build may read, and refuses what is above internal.
fn for_a_build<'de, D: Deserializer<'de>>(written: D) -> Result<Classification, D::Error> {
    let may_read = Classification::deserialize(written)?;
    match may_read {
        Classification::Public | Classification::Internal => Ok(may_read),
        Classification::Confidential | Classification::Restricted => Err(D::Error::custom(
            "A build changes code, and what changes code reads no confidential data: write `public` or `internal`.",
        )),
    }
}

/// Reads a table of the file as a `T`, and refuses any other value in its place: a list would else be read by position, with no kind and no key named.
fn table<'de, T: Deserialize<'de>, D: Deserializer<'de>>(written: D) -> Result<T, D::Error> {
    written.deserialize_any(Table(PhantomData))
}

/// Reads a `T` from a table alone.
struct Table<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for Table<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "a table, as `[kind.investigate]` is, with `may_read = \"internal\"` under it",
        )
    }

    fn visit_map<A: MapAccess<'de>>(self, table: A) -> Result<T, A::Error> {
        T::deserialize(MapAccessDeserializer::new(table))
    }
}

impl Sample for Kinds {
    /// Returns what an absent file says, all of it the program's own; and what one says that lets an investigation read internal data alone.
    fn samples() -> Vec<Self> {
        let lowered = EachKind {
            investigate: Investigate {
                may_read: Classification::Internal,
            },
            ..EachKind::default()
        };
        vec![Self::default(), Self { kind: lowered }]
    }
}
