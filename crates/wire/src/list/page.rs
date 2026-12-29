// SPDX-License-Identifier: Apache-2.0
//! The page that a list is answered in: what it lists, how many there are, and whether it was cut.
//!
//! A reader who is given ten of a hundred things and is not told so takes the ten for all. So a page says how many there are beside how many it lists. Its fields are its own, and [`Page::of`] alone makes one, so that no two of them disagree.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;

/// One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut and, where it was cut or lists nothing, what to know of the rest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Page<T> {
    /// What it lists: the first of the list's things, in the list's own order.
    items: Vec<T>,
    /// How many it lists.
    count: u32,
    /// How many there are in all, with those that it leaves out.
    total: u32,
    /// Whether it was cut: whether more stand after the last that it lists.
    truncated: bool,
    /// Where it was cut, how to see the rest, and where it lists nothing, what was read, in a sentence. Absent from a page that lists all that there is.
    #[serde(skip_serializing_if = "Option::is_none")]
    guidance: Option<String>,
}

impl<T> Page<T> {
    /// The most things that a page lists, and how many it lists where its caller names no number.
    pub const MOST: usize = 100;

    /// Returns the page of `all`, every thing of a list in the list's order: the first `limit` of them, and never more than [`Page::MOST`]. Where that cuts the list, or the list is empty, `guidance` is given how many there are in all, and returns the sentence that the page says of it.
    #[must_use]
    pub fn of(mut all: Vec<T>, limit: usize, guidance: impl FnOnce(u32) -> String) -> Self {
        let total = counted(&all);
        all.truncate(limit.min(Self::MOST));
        let count = counted(&all);
        let truncated = count < total;
        Self {
            items: all,
            count,
            total,
            truncated,
            guidance: (truncated || count == 0).then(|| guidance(total)),
        }
    }

    /// Returns how many there are in all.
    #[must_use]
    pub const fn total(&self) -> u32 {
        self.total
    }

    /// Returns whether it was cut.
    #[must_use]
    pub const fn truncated(&self) -> bool {
        self.truncated
    }
}

/// Returns how many `things` there are, as a page says it: a list of more than its number holds is said to have as many as it holds.
fn counted<T>(things: &[T]) -> u32 {
    u32::try_from(things.len()).unwrap_or(u32::MAX)
}

impl<T: Sample> Sample for Page<T> {
    /// Returns a whole page of the samples of `T`, and one of the first of them, which is cut where `T` gives more than one.
    fn samples() -> Vec<Self> {
        let page = |limit| Self::of(T::samples(), limit, |total| format!("There are {total}."));
        vec![page(Self::MOST), page(1)]
    }
}
