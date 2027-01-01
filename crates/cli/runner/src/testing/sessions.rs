// SPDX-License-Identifier: Apache-2.0
//! What the sessions of a pool are given, for a test that asks nothing of what they are.

use wire::Sample as _;
use wire::flow::PoolSessions;

use crate::Sessions;

/// Returns what the sessions of a pool are given where a test does not say: the values of a pool whose chart was given every one, by which a build runs the program's own image.
#[must_use]
pub fn sessions() -> Sessions {
    Sessions {
        values: PoolSessions::sample(),
        program: "https://cells.example".to_owned(),
        order_key: "the public half of the engine's key".to_owned(),
    }
}
