// SPDX-License-Identifier: Apache-2.0
//! No fault: one rule, on one line, with its reason.

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn kept() {
    // It reads what this machine holds, which is what it is about.
    // ast-grep-ignore: TEST-002.beside
    assert!(std::env::var("NO_SUCH_VARIABLE").is_err());
}
