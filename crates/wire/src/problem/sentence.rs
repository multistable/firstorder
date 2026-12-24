// SPDX-License-Identifier: Apache-2.0
//! A problem's sentence, made of what a reader of text said: its first letter a capital, and a full stop at its end.

/// Returns `said` as a sentence: its first letter a capital, and a full stop at its end.
pub(crate) fn sentence(said: &str) -> String {
    let opened = capital(said.trim());
    if opened.ends_with('.') {
        opened
    } else {
        format!("{opened}.")
    }
}

/// Returns `text` with its first letter a capital.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
