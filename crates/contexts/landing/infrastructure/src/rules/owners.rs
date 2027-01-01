// SPDX-License-Identifier: Apache-2.0
//! The owners file, as GitHub reads it: a line for each pattern of paths, with its owners after it, of which the last that matches a path decides who owns it.

/// The patterns that match every path of a repository. Another may, as two that part the paths between them, and is not plainly one.
const EVERY: [&str; 5] = ["*", "**", "/**", "**/*", "/**/*"];

/// Returns whether the owners file that holds `text` plainly gives every path an owner: a line of a pattern that matches every path names one, and no line after it leaves the paths that it matches with none. GitHub passes over a line whose form is wrong, so that one that holds a word that is no owner's name where an owner stands is never taken for a line that names one.
pub(super) fn every_path(text: &[u8]) -> bool {
    let text = String::from_utf8_lossy(text);
    let mut every = false;
    for line in text.lines() {
        let (pattern, owners) = parted(line.trim_start());
        if pattern.is_empty() || pattern.starts_with('#') {
            continue;
        }
        // What follows a `#` that opens a word is a remark.
        let words = owners.split_whitespace();
        let mut owners = words.take_while(|word| !word.starts_with('#')).peekable();
        let owned = owners.peek().is_some() && owners.all(is_an_owner);
        every = owned && (every || EVERY.contains(&pattern));
    }
    every
}

/// Returns the pattern that `line` begins with, and what stands after it: it ends at the first space that no `\` stands before.
fn parted(line: &str) -> (&str, &str) {
    let mut escaped = false;
    let end = line.find(|letter: char| {
        let ends = letter.is_whitespace() && !escaped;
        escaped = letter == '\\';
        ends
    });
    line.split_at(end.unwrap_or(line.len()))
}

/// Returns whether `word` has the form of an owner: a person's name after an `@` that opens it, a team's there after its organisation's and one `/`, or an address of mail, which has text on both sides of its `@` and no `/` after it. A mark that no such name holds, as a comma after it, makes it none.
fn is_an_owner(word: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "-_.".contains(letter);
    word.split_once('@').is_some_and(|(before, name)| {
        let most = if before.is_empty() { 2 } else { 1 };
        name.split('/').count() <= most
            && name
                .split('/')
                .all(|part| !part.is_empty() && part.chars().all(plain))
    })
}
