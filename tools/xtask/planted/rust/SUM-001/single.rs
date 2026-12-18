// SPDX-License-Identifier: Apache-2.0
//! A planted fault, in a `match` of one arm over a set of one case.

/// A set of one case, as a set of ours is born.
pub(crate) enum Code {
    /// The one case.
    Usage,
}

/// Whether a refusal of `code` is worth trying again.
pub(crate) fn retryable(code: &Code) -> bool {
    // The fault: the arm takes a case added later (with `match_single_binding` beside).
    match code {
        _ => false,
    }
}
