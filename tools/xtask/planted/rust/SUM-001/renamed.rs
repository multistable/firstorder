// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use crate::said::Command as C;

fn one(said: Said) -> u8 {
    // The fault: a new case would be taken by the `else`.
    if let C::Move { .. } = said { 1 } else { 0 }
}
