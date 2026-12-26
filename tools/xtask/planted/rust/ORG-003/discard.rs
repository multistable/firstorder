// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: all that the session holds is discarded, its settings among it.
    let statement = "DISCARD ALL";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
