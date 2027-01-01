// SPDX-License-Identifier: Apache-2.0
//! The shape that every object has, whatever its collection: its id, its etag, its generation, who manages it, its spec, the defaults in force beside the spec, and its status.
//!
//! An object carries no kind, since its collection is in its address. Its spec is what a client wrote and nothing more, so that a client that writes the same spec again changes nothing. Its defaults and its status are the server's, and no write sets them.
//!
//! A field marked `readOnly` is the server's own: the contract says so to a client, and [`Write::read`](crate::object::Write::read) drops each field that is marked, so that what a write drops is listed here alone.

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::ops::RangeInclusive;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::board::{GREATEST_EXACT, name, slug_id};
use crate::{Code, Grows, Open, Refusal, Time};

slug_id!(
    /// An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
    Id,
    "object"
);

impl Id {
    /// Returns the id `text`, for the samples, and for the one id of an organisation's settings.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// How a slug may end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// With a letter or a digit, so that a cluster takes it as a name: each id that `slug_id!` declares, an object's, a channel's, a tag's and a role's.
    LetterOrDigit,
    /// With a hyphen too: an organisation's id. The organisation's id keeps its published pattern, which admits a final hyphen; a change of its own narrows it, since the door refuses to narrow a published shape.
    OrHyphen,
}

/// Whether `text` is a slug of `lengths` characters that ends as `ending` says: a lower-case letter, then lower-case letters, digits and hyphens. An object's id, a channel's, a tag's and a role's are each one, of the length and the ending that `slug_id!` gives them; an organisation's is one of its own length and ending.
pub(crate) fn slug(text: &str, lengths: RangeInclusive<usize>, ending: Ending) -> bool {
    let bytes = text.as_bytes();
    let begins = bytes.first().is_some_and(u8::is_ascii_lowercase);
    let ends = bytes.last().is_some_and(|byte| match ending {
        Ending::LetterOrDigit => byte.is_ascii_lowercase() || byte.is_ascii_digit(),
        Ending::OrHyphen => true,
    });
    let holds = bytes
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
    begins && ends && holds && lengths.contains(&bytes.len())
}

/// What a client sends back to say which state of an object it read. It is opaque: a client compares it and never reads into it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Etag(String);

impl Etag {
    /// Returns the etag `text`, as the store that keeps the object gives it.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// How many writes to its spec an object has had, from 1, at most 2^53 − 1. It rises on a write to the spec alone.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "u64")]
pub struct Generation(#[schemars(range(min = 1, max = 9_007_199_254_740_991_u64))] NonZeroU64);

impl Generation {
    /// The generation of an object that has just been made.
    pub const FIRST: Self = Self(NonZeroU64::MIN);

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }

    /// Returns the generation after this one. None after the greatest, 2^53 − 1.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        Self::try_from(self.0.get().saturating_add(1)).ok()
    }
}

impl TryFrom<u64> for Generation {
    type Error = Refusal;

    /// Reads a generation, and refuses 0 and any number past 2^53 − 1.
    fn try_from(n: u64) -> Result<Self, Refusal> {
        NonZeroU64::new(n)
            .filter(|n| n.get() <= GREATEST_EXACT)
            .map(Self)
            .ok_or_else(|| {
                Refusal::new(
                    Code::BadRef,
                    "An object's generation is a whole number from 1 to 9007199254740991.",
                )
            })
    }
}

/// Who manages an object, from a set that may grow: a manager that writes it with no person at hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Manager {
    /// A folder's applier, which writes the objects of a folder of files.
    Files,
    /// A Terraform workspace.
    Terraform,
}

impl Grows for Manager {}

name!(
    /// A manager's own id: which folder's applier, or which Terraform workspace.
    ManagerId,
    "manager's id"
);

/// The manager of an object that one manages, and that manager's own id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ManagedBy {
    /// Which manager it is.
    pub manager: Open<Manager>,
    /// The manager's own id.
    pub id: ManagerId,
}

/// Where a value in force comes from, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The program, which gives it.
    Binary,
    /// The forge that holds the repository, which alone says the value: it is absent until the program has read it there.
    Forge,
}

impl Grows for Source {}

/// A value in force that a spec leaves out, and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InForce {
    /// The value, as the field of the spec would write it. Absent where the source alone knows it and the program has not read it there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// Where it comes from.
    pub from: Open<Source>,
}

/// Whether a condition holds: one of three, a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Holds {
    /// It holds.
    True,
    /// It does not hold.
    False,
    /// The server does not know.
    Unknown,
}

/// What an object is waiting on or failing at, said where one word of state would say too little.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Condition {
    /// What the condition is about, as one word: `Removing` is an object whose removal has begun.
    #[serde(rename = "type")]
    #[schemars(length(min = 1))]
    pub condition_type: String,
    /// Whether it holds.
    pub holds: Holds,
    /// Why it holds as it does, as one word.
    #[schemars(regex(pattern = r"^[A-Za-z][A-Za-z0-9]*$"))]
    pub reason: String,
    /// Why it holds as it does, in a sentence.
    pub message: String,
    /// Since when it has held as it does.
    pub since: Time,
}

/// An object's status: the server's alone, which no write sets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Status {
    /// The generation that the server last acted on.
    pub(crate) observed: Generation,
    /// What the object is waiting on or failing at; none where it waits on nothing.
    pub(crate) conditions: Vec<Condition>,
}

impl Status {
    /// Returns the generation that the server last acted on.
    #[must_use]
    pub const fn observed(&self) -> Generation {
        self.observed
    }

    /// Returns what the object is waiting on or failing at.
    #[must_use]
    pub fn conditions(&self) -> &[Condition] {
        &self.conditions
    }
}

/// An object of a collection: its id, which state of it this is, who manages it, what a client wrote of it, the values in force beside that, and what the server observed of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Object<S> {
    /// Its id, which its maker chose.
    #[schemars(extend("x-fixed" = true))]
    pub id: Id,
    /// Which state of it this is, for a write to send back.
    #[schemars(extend("readOnly" = true))]
    pub etag: Etag,
    /// How many writes to its spec it has had.
    #[schemars(extend("readOnly" = true))]
    pub generation: Generation,
    /// Who manages it. Absent while it is managed by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<ManagedBy>,
    /// What a client wrote of it, and only that.
    pub spec: S,
    /// Each value in force that its spec leaves out, by the field's name, with where it comes from.
    #[schemars(extend("readOnly" = true))]
    pub defaults: BTreeMap<String, InForce>,
    /// What the server observed of it.
    #[schemars(extend("readOnly" = true))]
    pub status: Status,
}

impl<S> Object<S> {
    /// Returns the object of `spec`, with `defaults` beside it, as kept under `id` at `etag` and `generation`, managed by `managed_by`. The server acts on a write in the unit that makes it, so its status has observed its generation and waits on nothing.
    ///
    /// Its status is the server's. This is the one way to build one by hand, as the second example shows that no code outside this crate can; outside it, a status is read from what the server answered. A client's write never sets one: it is read by [`Write::read`](crate::object::Write::read), whose type holds no status. Of these two, the first compiles, since it gives back the status that it is given, and the second, which forges another from it by filling in its fields, is refused, since every field is private:
    ///
    /// ```
    /// use firstorder_wire::object::Status;
    ///
    /// fn given(one: Status) -> Status {
    ///     one
    /// }
    /// ```
    ///
    /// ```compile_fail,E0451
    /// use firstorder_wire::object::Status;
    ///
    /// fn given(one: Status) -> Status {
    ///     Status { ..one }
    /// }
    /// ```
    #[must_use]
    pub const fn new(
        id: Id,
        etag: Etag,
        generation: Generation,
        managed_by: Option<ManagedBy>,
        spec: S,
        defaults: BTreeMap<String, InForce>,
    ) -> Self {
        Self {
            id,
            etag,
            generation,
            managed_by,
            spec,
            defaults,
            status: Status {
                observed: generation,
                conditions: Vec::new(),
            },
        }
    }
}
