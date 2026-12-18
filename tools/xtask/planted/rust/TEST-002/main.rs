// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {}

/// The words are there.
///
/// Scenario: the program's own words are read.
///
/// Expected behavior:
/// - there is one at least.
#[test]
fn the_words_are_there() {
    // The fault: they are another machine's on another machine.
    assert!(std::env::args().next().is_some());
}
