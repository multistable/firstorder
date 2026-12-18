// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use other::Event as X;

fn one(said: Said) -> u8 {
    // The fault: a new case would be taken as no match.
    u8::from(matches!(said, Event::Done))
}
