// SPDX-License-Identifier: Apache-2.0
//! Credentials in a text: which of a closed list of forms a text holds, and where, told by its characters alone.
//!
//! It knows text and nothing of what the text is part of. It asks nobody whether a credential still opens anything, and it never gives one back: what it finds, it says by its form and its place.

mod form;
mod reading;

pub use form::Form;

use reading::Reading;

/// A credential that a text holds, by its form and its place, and never by its characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// Its form.
    pub form: Form,
    /// The place of its first character in the text, the text's own first being 1.
    pub from: usize,
    /// The place of its last character.
    pub to: usize,
}

/// Returns each credential that `text` holds of a form that [`Form`] lists, in the order of their places. The search goes on after each one's end, so that no two of them share a character. The time that it takes grows with the length of `text`, and not faster, whatever `text` holds.
#[must_use]
pub fn found(text: &str) -> Vec<Found> {
    let mut reading = Reading::of(text);
    let mut all = Vec::new();
    // The byte that is looked at, and how many characters stand before it.
    let (mut at, mut before) = (0, 0);
    while at < text.len() {
        if let Some((form, length)) = reading.at(at) {
            // A private key may hold characters of more than one byte between its lines, so `at` goes on by its bytes, and both places are said in its characters.
            let held = text.get(at..at + length).unwrap_or_default();
            let characters = held.chars().count();
            all.push(Found {
                form,
                from: before + 1,
                to: before + characters,
            });
            at += length;
            before += characters;
            continue;
        }
        at += 1;
        if text.is_char_boundary(at) {
            before += 1;
        }
    }
    all
}
