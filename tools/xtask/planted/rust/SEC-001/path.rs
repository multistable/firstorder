// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    // The fault: the shell is named by its path, and `Command` by its own.
    let _ = std::process::Command::new("/bin/bash").status();
}
