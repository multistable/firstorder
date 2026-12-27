// SPDX-License-Identifier: Apache-2.0
//! The etag of an object: which state of it a client read, worked out from the object itself each time that it is asked for and kept nowhere, so that it never says another state than the one that is kept.

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use wire::object::{Etag, Generation, Id, ManagedBy};

use crate::chain::canonical::Canonical;

/// Returns the etag of the object `id` of `collection`, at `generation`, managed by `manager` or by hand, whose spec is `spec`: the SHA-256, as 64 lower-case hexadecimal digits, of one JSON object in the form of RFC 8785, with no newline after it, whose members are `collection`, `generation`, `id`, `manager`, null where it is managed by hand, and `spec`. So two objects that differ in any of the five have two etags, and an object that nobody wrote since it was read has the one that was read.
///
/// None where the spec has no canonical text: it holds a number that is not whole, or one further from 0 than 2^53 − 1.
#[must_use]
pub fn etag<S: Serialize>(
    collection: &str,
    id: &Id,
    generation: Generation,
    manager: Option<&ManagedBy>,
    spec: &S,
) -> Option<Etag> {
    let covered = Value::from_iter([
        ("collection", Value::from(collection)),
        ("generation", serde_json::to_value(generation).ok()?),
        ("id", Value::from(id.as_str())),
        ("manager", serde_json::to_value(manager).ok()?),
        ("spec", serde_json::to_value(spec).ok()?),
    ]);
    let text = serde_json::from_value::<Canonical>(covered)
        .ok()?
        .to_string();
    Some(Etag::new(&hex::encode(Sha256::digest(text))))
}
