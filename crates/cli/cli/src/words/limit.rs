// SPDX-License-Identifier: Apache-2.0
//! `--limit`, how many things a command that lists them answers at the most: the one flag, and the one reader of its value, so that each command that takes it says it, reads it and refuses it alike.

use wire::Page;
use wire::log::FeedPage;

use super::{Flag, Given, Unread, Written};

/// The most that `--limit` takes, and what it is where a line leaves it out: the most things that a page lists.
const MOST: usize = Page::<()>::MOST;

// The flag says one number, and `feed`, which takes it too, answers in a shape that has a most of its own.
const _: () = assert!(
    FeedPage::MOST == MOST,
    "`--limit` says one number, and a page of the feed and a page of a list hold two different ones at the most"
);

/// A value of `--limit`, as a word of a line, which [`number`] reads.
const VALUE: Written = Written {
    how: "a whole number from 1 to 100",
    reads: |word| number(word).is_some(),
    found: None,
};

/// `--limit`, how many things a command lists at the most, as [`limit_of`] reads it, and which a line may leave out.
pub(crate) const LIMIT: Flag = Flag::written("--limit", VALUE);

/// Returns how many things the line that gave `given` asks for at the most: the value of `--limit`, or, where the line leaves it out, the most that it takes.
///
/// # Errors
///
/// Why the form does not take a value that is no such number, which the program said before the leaf ran.
pub(crate) fn limit_of(given: &Given<'_>) -> Result<usize, Unread> {
    given.value(LIMIT.name).map_or(Ok(MOST), |word| {
        number(word).ok_or_else(|| VALUE.unread(LIMIT.name))
    })
}

/// Returns the number that `word` names, from 1 to [`MOST`], in decimal digits alone, so that neither a sign nor a space is read; none where it names none.
fn number(word: &str) -> Option<usize> {
    Some(word)
        .filter(|word| word.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|word| word.parse().ok())
        .filter(|limit| (1..=MOST).contains(limit))
}
