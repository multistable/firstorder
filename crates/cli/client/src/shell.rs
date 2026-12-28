// SPDX-License-Identifier: Apache-2.0
//! A word of a line that a caller is given to run, in a next action or in a fix, written so that a shell that runs the line as it is written reads it back as that one word.

/// Returns `word` as a shell reads it back as one word: as it is where it holds only letters, digits and `-_./:@%+,`, and `=` and `#` after its first letter, since a shell reads a `#` that begins a word as a comment, and `zsh` reads `=ls` as the path of the program `ls`; and between single quotes otherwise.
#[must_use]
pub fn quoted(word: &str) -> String {
    let plain = !word.is_empty()
        && !word.starts_with(['#', '='])
        && word
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_./:@%+,=#".contains(letter));
    if plain {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}
