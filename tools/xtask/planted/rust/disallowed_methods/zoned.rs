// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// Reads the clock through jiff's time in a zone.
pub(crate) fn read() {
    // The fault: the clock is a parameter, in any time zone.
    let _ = jiff::ZonedDateTime::now();
}
