// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    let branch = std::env::args().nth(1).unwrap_or_default();
    // The fault: the branch's name is read as a part of the script.
    let _ = Command::new("sh")
        .arg("-c")
        .arg(format!("git switch {branch}"))
        .status();
}
