// SPDX-License-Identifier: Apache-2.0
//! Text that a reader does not see: the characters that change what a text says without showing themselves, which a person reading it on a screen would not see.
//!
//! It knows text alone, and nothing of what the text is part of, so that whatever else needs to find such text, or to leave it out, uses this one list.

use std::ops::RangeInclusive;

/// The characters that hide text, by their ranges: the bidirectional controls, which reorder what is shown (Unicode's property `Bidi_Control`); the zero-width space and the zero-width non-joiner; the word joiner; the byte-order mark, wherever it stands; the tag characters; and the supplementary variation selectors. The zero-width joiner and the two variation selectors of emoji, U+FE0E and U+FE0F, are not among them, since ordinary text holds them.
pub const HIDDEN: &[RangeInclusive<char>] = &[
    '\u{061c}'..='\u{061c}',
    '\u{200b}'..='\u{200c}',
    '\u{200e}'..='\u{200f}',
    '\u{202a}'..='\u{202e}',
    '\u{2060}'..='\u{2060}',
    '\u{2066}'..='\u{2069}',
    '\u{feff}'..='\u{feff}',
    '\u{e0000}'..='\u{e007f}',
    '\u{e0100}'..='\u{e01ef}',
];

/// Returns whether `text` holds a character of [`HIDDEN`].
#[must_use]
pub fn hides(text: &str) -> bool {
    text.chars().any(hidden)
}

/// Returns `text` without each character of [`HIDDEN`] that it holds, and with every other as it stands: nothing, where it holds no other.
#[must_use]
pub fn without(text: &str) -> String {
    text.chars().filter(|letter| !hidden(*letter)).collect()
}

/// Returns whether `letter` is one of [`HIDDEN`].
fn hidden(letter: char) -> bool {
    HIDDEN.iter().any(|range| range.contains(&letter))
}
