// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use crate::said::{Event, Other};

fn one(said: Said) -> u8 {
    // The fault: a new case would be taken by the `else`.
    let Event::Asked { .. } = said else {
        return 0;
    };
    1
}
