// SPDX-License-Identifier: Apache-2.0
//! The page that a list is answered in: what it lists, how many there are, and whether it was cut.
//!
//! A reader who is given ten of a hundred things and is not told so takes the ten for all. So a page says how many there are beside how many it lists. Its fields are its own, and [`Page::of`] and [`Page::within`] alone make one, so that no two of them disagree.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;

/// One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut and, where it was cut or lists nothing, what to know of the rest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Page<T> {
    /// What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
    items: Vec<T>,
    /// How many it lists.
    count: u32,
    /// How many there are in all, with those that it leaves out.
    total: u32,
    /// Whether it was cut: whether more stand after the last that it lists.
    truncated: bool,
    /// Where the page was cut, what to know of the rest, and where it is empty, what was read, in one sentence. Absent from every other page.
    #[serde(skip_serializing_if = "Option::is_none")]
    guidance: Option<String>,
}

impl<T> Page<T> {
    /// The most things that a page lists, and how many it lists where its caller names no number.
    pub const MOST: usize = 100;

    /// Returns the page of `all`, every thing of a list in the list's order: the first `limit` of them, and never more than [`Page::MOST`]. Where that cuts the list, or the list is empty, `guidance` is given how many there are in all, and returns the sentence that the page says of it.
    #[must_use]
    pub fn of(all: Vec<T>, limit: usize, guidance: impl FnOnce(u32) -> String) -> Self {
        let total = counted(&all);
        Self::cut(all, limit.min(Self::MOST), total, |total, _| {
            guidance(total)
        })
    }

    /// Returns the page of `all`, every thing of a list in the list's order, that begins at the thing numbered `start`, from 0: `limit` of them, and never more than [`Page::MOST`], and fewer where more would take it past `bytes` as JSON writes them, the answer about them counted in as [`AROUND`]. It lists one at the least where any stands there, so that a reader who goes on from the last that it lists always goes on; a thing that is past `bytes` alone is so listed alone, whatever it holds. Where more follow, or it lists nothing, `guidance` is given how many there are in all and the last that it lists, none where it lists nothing, and returns the sentence that the page says of it.
    #[must_use]
    pub fn within(
        all: Vec<T>,
        start: usize,
        limit: usize,
        bytes: u64,
        guidance: impl FnOnce(u32, Option<&T>) -> String,
    ) -> Self
    where
        T: Serialize,
    {
        let total = counted(&all);
        let following: Vec<T> = all.into_iter().skip(start).collect();
        let mut held = AROUND;
        let fits = following
            .iter()
            .take(limit.min(Self::MOST))
            .take_while(|thing| {
                held = held.saturating_add(written(thing));
                held <= bytes
            })
            .count();
        Self::cut(following, fits.max(1), total, guidance)
    }

    /// Returns the page of the first `most` of `following`, of a list of `total` things, as [`Page::within`] says it.
    fn cut(
        mut following: Vec<T>,
        most: usize,
        total: u32,
        guidance: impl FnOnce(u32, Option<&T>) -> String,
    ) -> Self {
        let truncated = most < following.len();
        following.truncate(most);
        let told = truncated || following.is_empty();
        Self {
            count: counted(&following),
            total,
            truncated,
            guidance: told.then(|| guidance(total, following.last())),
            items: following,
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

/// The bytes that [`Page::within`] keeps for what an answer writes about a page's things: the envelope, the page's counts and its sentence.
const AROUND: u64 = 4096;

/// Returns how many bytes JSON writes `thing` in among a page's things, with the comma after it. One that is not written counts as the most that there are.
fn written<T: Serialize>(thing: &T) -> u64 {
    serde_json::to_vec(thing)
        .ok()
        .and_then(|text| u64::try_from(text.len()).ok())
        .map_or(u64::MAX, |bytes| bytes.saturating_add(1))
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
