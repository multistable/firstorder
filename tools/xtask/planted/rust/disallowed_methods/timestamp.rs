// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// Reads the clock through jiff's instant.
pub(crate) fn read() {
    // The fault: the clock is a parameter, through jiff as well.
    let _ = jiff::Timestamp::now();
}
