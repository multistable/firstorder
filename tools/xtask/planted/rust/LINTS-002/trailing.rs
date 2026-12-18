// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn trailing() {
    // The fault: it hides its own line, and says no rule.
    let _ = 1; // ast-grep-ignore
}
