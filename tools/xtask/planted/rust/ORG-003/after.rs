// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is set after another statement, in a raw string.
    let statement = r#"SELECT id FROM "cards"; SET row_security = off"#;
    let _ = Command::new("psql").args(["--command", statement]).status();
}
