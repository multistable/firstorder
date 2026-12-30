// SPDX-License-Identifier: Apache-2.0
//! `permission list`: the permissions that the program publishes, each with what is said of it. The list is the program's own, so no server is asked, and nothing is said of what the caller holds.

use wire::access::{Permission, PublishedPermission};
use wire::{Envelope, Page};

use crate::answers::misread;
use crate::commands::PERMISSION_LIST;
use crate::words::{Given, Written};

/// How many things a list that answers in a [`Page`] answers at the most, as a word of a line, which [`limited`] reads.
pub(crate) const LIMIT: Written = Written {
    how: "a whole number from 1 to 100",
    reads: |word| limited(word, Page::<PublishedPermission>::MOST).is_some(),
    found: None,
};

/// Returns the number that `word` names, from 1 to `most`, the most that a page holds, in decimal digits alone, so that neither a sign nor a space is read; none where it names none: the one reader of a value of `--limit`.
pub(crate) fn limited(word: &str, most: usize) -> Option<usize> {
    Some(word)
        .filter(|word| word.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|word| word.parse().ok())
        .filter(|limit| (1..=most).contains(limit))
}

/// Answers `permission list` with what its form read of the words after its own: a page of the published permissions, in the order of the program's list, as many as `--limit` says; and, where it was cut, the line that lists them all, which one page holds.
pub(crate) fn answer(given: &Given<'_>) -> Envelope<Page<PublishedPermission>> {
    let most = Page::<PublishedPermission>::MOST;
    let limit = given
        .value("--limit")
        .map_or(Some(most), |word| limited(word, most));
    let Some(limit) = limit else {
        return misread(&PERMISSION_LIST, &LIMIT.unread("--limit"));
    };
    let published = Permission::ALL.iter().copied().map(Into::into).collect();
    let page = Page::of(published, limit, |total| {
        format!("`--limit {total}` lists all {total}.")
    });
    let all = page.total().to_string();
    let next = page
        .truncated()
        .then(|| PERMISSION_LIST.again(&given.clone().with("--limit", &all)));
    Envelope::answered(&PERMISSION_LIST.line(), page, next.into_iter().collect())
        .with_args(PERMISSION_LIST.args(given))
}
