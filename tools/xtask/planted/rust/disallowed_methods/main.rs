// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

mod timestamp;
mod zoned;

fn main() {
    // The fault: the clock is a parameter.
    let _ = std::time::Instant::now();
    timestamp::read();
    zoned::read();
}
