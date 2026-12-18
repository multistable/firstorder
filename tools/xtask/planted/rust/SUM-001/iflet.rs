// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn first(said: &Said) -> u8 {
    // The fault: a new case would be taken by the `else`.
    if let Said::Asked { by, at } = said {
        by + at
    } else {
        0
    }
}
