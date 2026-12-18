// SPDX-License-Identifier: Apache-2.0
//! A planted fault, in a `match` of one arm that binds a name to whatever is left.

use crate::single::Code;

/// Whether a refusal of `code` is worth trying again.
pub(crate) fn retryable(code: &Code) -> bool {
    // The fault: the arm takes a case added later (with `match_single_binding` beside).
    match code {
        other => crate::single::retryable(other),
    }
}
