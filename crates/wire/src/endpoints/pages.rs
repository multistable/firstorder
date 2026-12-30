// SPDX-License-Identifier: Apache-2.0
//! What each read that lists a collection shares, whichever the collection is: the names that its query may hold, the reader of the one that is a number, and the most bytes of its answer; and the one reader of any number that a query, or a word of a command line, holds in digits.

use std::str::FromStr;

use super::table::Query;
use crate::Page;

/// The names that the query of a read that lists a collection may hold: [`PAGE_LIMIT`], and [`AFTER`](super::AFTER) with an object's id.
pub(super) const LISTED: &[Query] = &[Query::Limit, Query::AfterId];

/// The name of the query that says how many objects a page holds at the most, as [`page_limit`] reads it. Without it the page holds [`Page::MOST`] at the most.
pub const PAGE_LIMIT: &str = "limit";

/// The most bytes of an answer's body that the program's client reads, 10 MiB: it refuses a longer one. A page of a list ends before it. The server sets no bound to the read of the whole policy, at [`POLICY_AT`](super::POLICY_AT), so that `policy show` of a longer one is refused by the client.
pub const LONGEST_ANSWER: u64 = 10 * 1024 * 1024;

/// Returns how many objects `text`, a value of [`PAGE_LIMIT`], asks for: a whole number from 1 to [`Page::MOST`], in decimal digits alone, so that neither a sign nor a space is read. None where it asks for no such number.
#[must_use]
pub fn page_limit(text: &str) -> Option<usize> {
    number(text).filter(|limit| (1..=Page::<()>::MOST).contains(limit))
}

/// Returns the number that `text` names in decimal digits alone, so that neither a sign nor a space is read; none where it names none that `N` holds. Whatever takes a number in a query or in a word of a command line reads it here, each within its own bounds, so that they all read digits alike.
#[must_use]
pub fn number<N: FromStr>(text: &str) -> Option<N> {
    Some(text)
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
}
