// SPDX-License-Identifier: Apache-2.0
//! No fault: a sentence that begins with the word, a row that is changed, and a setting that is read are none.

use std::process::Command;

fn main() {
    let sentences = [
        "Set `org` to the organisation's id.",
        "SET is a verb of SQL; Reset the clock, and discard the rest.",
        "UPDATE cards SET revision = 1; UPDATE cards\n    SET hidden = true",
        "MERGE INTO cards USING moved ON true WHEN MATCHED THEN UPDATE SET revision = 1",
        "SELECT current_setting('firstorder.org', true)",
    ];
    let _ = Command::new("psql").args(sentences).status();
}
