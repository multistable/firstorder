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

/// Returns `text` with its first letter a capital, as a sentence that opens with a name of a part begins.
///
/// # Examples
///
/// ```
/// assert_eq!(firstorder_wire::capital("the piece `a` needs itself"), "The piece `a` needs itself");
/// assert_eq!(firstorder_wire::capital(""), "");
/// ```
#[must_use]
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
