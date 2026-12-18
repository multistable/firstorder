// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn quote() -> char {
    // The fault: A quote in a character hides the comment.
    let quote = '"'; // ast-grep-ignore
    quote
}
