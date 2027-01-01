// SPDX-License-Identifier: Apache-2.0
//! The owners file, as GitHub reads it: a line for each pattern of paths, with its owners after it, of which the last that matches a path decides who owns it.

/// The patterns that match every path of a repository. Another may, as two that part the paths between them, and is not plainly one.
const EVERY: [&str; 5] = ["*", "**", "/**", "**/*", "/**/*"];

/// Returns whether the owners file that holds `text` plainly gives every path an owner: a line of a pattern that matches every path names one, and no line after it leaves the paths that it matches with none.
pub(super) fn every_path(text: &[u8]) -> bool {
    let text = String::from_utf8_lossy(text);
    let mut every = false;
    for line in text.lines() {
        // What follows a `#` that opens a word is a remark.
        let mut words = line
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'));
        let Some(pattern) = words.next() else {
            continue;
        };
        let owned = words.any(|word| word.contains('@'));
        every = owned && (every || EVERY.contains(&pattern));
    }
    every
}
