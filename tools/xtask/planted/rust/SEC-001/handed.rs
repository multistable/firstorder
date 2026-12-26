// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    let title = std::env::args().nth(1).unwrap_or_default();
    // The fault: another program is handed a shell to start, and the shell a script.
    let words = ["exec", "a", "sh", "-ec", &title];
    let _ = Command::new("docker").args(words).status();
}
