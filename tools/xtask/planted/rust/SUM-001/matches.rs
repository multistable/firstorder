// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn first(said: &Said) -> bool {
    // The fault: a new case would be taken as no match.
    matches!(said, Said::Asked { .. })
}
