// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn spans() -> &'static str {
    "a
    The fault: the end of a string that spans lines hides the comment.
    b"; // ast-grep-ignore
    "c"
}
