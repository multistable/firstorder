// SPDX-License-Identifier: Apache-2.0
//! `--limit`, how many things a command that lists them answers at the most, and `--after`, the thing after which a page of a list in the log's order begins: the one flag of each, and the one reader of its value, so that each command that takes it says it, reads it and refuses it alike.

use wire::Page;
use wire::board::Seq;
use wire::endpoints::{after, page_limit};
use wire::log::FeedPage;

use super::{Flag, Given, Unread, Written};

/// The most that `--limit` takes, and what it is where a line leaves it out: the most things that a page lists.
const MOST: usize = Page::<()>::MOST;

// The flag says one number, and `feed`, which takes it too, answers in a shape that has a most of its own.
const _: () = assert!(
    FeedPage::MOST == MOST,
    "`--limit` says one number, and a page of the feed and a page of a list hold two different ones at the most"
);

/// A value of `--limit`, as a word of a line, which [`page_limit`] reads, as it reads the query of a list.
const VALUE: Written = Written {
    how: "a whole number from 1 to 100",
    reads: |word| page_limit(word).is_some(),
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
        page_limit(word).ok_or_else(|| VALUE.unread(LIMIT.name))
    })
}

/// The thing after which a page of a list begins, by the number of the line that made it, as a word of a line, read as the endpoint reads it: [`wire::endpoints::after`].
const LINE: Written = Written {
    how: "a line's number, from 1",
    reads: |word| after(word).is_some(),
    found: Some("as an earlier page gives it under `after`"),
};

/// `--after`, the thing after which a page of a list begins, by its line's number, as [`after_of`] reads it, and which a line may leave out. The feed's own, whose earlier page gives it at its end, stands in its leaf's file.
pub(crate) const AFTER: Flag = Flag::written("--after", LINE);

/// Returns the line that the value of `--after` of the line that gave `given` names; none where the line leaves it out, so that the page begins at the list's first thing.
///
/// # Errors
///
/// Why the form does not take a value that is no line's number, which the program said before the leaf ran.
pub(crate) fn after_of(given: &Given<'_>) -> Result<Option<Seq>, Unread> {
    let after = given
        .value(AFTER.name)
        .map(|word| after(word).ok_or_else(|| LINE.unread(AFTER.name)));
    after.transpose()
}
