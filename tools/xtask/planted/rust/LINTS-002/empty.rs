// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn empty() {
    // The fault, two lines down: a comment with no words is no reason.
    //
    // ast-grep-ignore: TEST-002
    let _ = 1;
}
