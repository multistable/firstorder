// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: keys from their text.

use firstorder_objects::Key;

/// Returns the key written `text`.
pub(crate) fn key(text: &str) -> Key {
    Key::read(text).unwrap()
}
