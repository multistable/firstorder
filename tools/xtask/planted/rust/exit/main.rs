// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    end();
}

/// Ends the program.
fn end() {
    // The fault: nothing that is open is closed.
    std::process::exit(1);
}
