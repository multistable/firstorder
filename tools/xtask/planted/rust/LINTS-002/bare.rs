// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn bare() {
    let _ = 1;
    /* The fault: it says no reason, since no line comment stands above it. */
    // ast-grep-ignore: TEST-002
    let _ = 2;
}
