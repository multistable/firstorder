// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    ask(true);
}

/// Asks.
// The fault: a call does not say what it chooses.
fn ask(_again: bool) {}
