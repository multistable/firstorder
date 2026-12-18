// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn it_reads() {
    // The fault: it reads what this machine holds.
    assert!(stdin().lines().count() > 0);
}
