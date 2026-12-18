// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::io::ErrorKind;

fn one(said: Said) -> u8 {
    // The fault: another crate's set by its bare name is taken as ours.
    u8::from(matches!(said.kind(), ErrorKind::NotFound))
}
