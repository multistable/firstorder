// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is set by its name, for the whole session.
    let statement = "SET search_path TO acme";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
