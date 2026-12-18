// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn raw() -> &'static str {
    // The fault: A raw string hides the comment.
    let raw = r#"a"b"#; // ast-grep-ignore
    raw
}
