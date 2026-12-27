// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: every setting of the session is reset, the organisation's among them.
    let statement = "RESET ALL";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
