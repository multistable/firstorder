// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn first(said: &crate::Said) -> u8 {
    // The fault: a new case would be taken by the `else`.
    let crate::Said::Asked { by, at } = said else {
        return 0;
    };
    by + at
}
