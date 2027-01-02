// SPDX-License-Identifier: Apache-2.0
//! What is told of a card by its yes, and since when: short of the gate, that it waits for one or has it, and past the gate, where a build would begin, that it has none; and on either side, that a tag says that nobody accepts it.

use wire::board::TagId;
use wire::flow::Since;

use super::super::marks::Marked;
use super::super::{CardState, Decided, Gate};
use super::Known;
use super::since::Place;

impl Known<'_> {
    /// Returns the state (of a card) of one that stands short of the gate and has nothing new, and since when: that it waits for its yes, since it entered its column, or that a tag says that nobody gives it one; or, where it has its yes, as one that was opened again or moved back keeps it, that it does. Where a tag says then that nobody accepts it, or its type asks no yes, nothing new has come to it, and no more is told: of such a tag, since the first of the lines (of the log) that put one on it which still stands, since no word of it names the tag.
    pub(super) fn at_the_gate(&self, since: Since) -> (CardState, Since) {
        let barred_by = self.detail.barred_by.as_ref();
        match (self.situation.gate, self.situation.decided, barred_by) {
            (Gate::Ungated, Decided::Awaited | Decided::Yes | Decided::No, _) => {
                (CardState::NothingNew, since)
            }
            (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No, None) => {
                (CardState::AwaitsYes, self.entered().into())
            }
            (Gate::Gated | Gate::Untyped, Decided::Awaited | Decided::No, Some(tag)) => {
                self.nobody_accepts(tag, &Place::Settled)
            }
            (Gate::Gated | Gate::Untyped, Decided::Yes, Some(_)) => {
                let since = self.in_its_column(self.first_bar(), &Place::Settled);
                (CardState::NothingNew, since)
            }
            (Gate::Gated | Gate::Untyped, Decided::Yes, None) => {
                let needs = self.untagged(None).chain([Marked::Accepted]);
                let since = self.in_its_column(needs, &Place::Settled);
                (CardState::HasItsYes, since)
            }
        }
    }

    /// Returns the state (of a card) of one that stands past the gate with no yes, where a build would begin, and since when: that an engineer accepts it where it stands; or, where a tag says that nobody accepts it, that, since the board takes no yes then of a card that the program holds.
    pub(super) fn with_no_yes(&self) -> (CardState, Since) {
        if let Some(tag) = &self.detail.barred_by {
            return self.nobody_accepts(tag, &Place::Due);
        }
        let since = self.in_its_column(self.untagged(None), &Place::Due);
        (CardState::NoYes, since)
    }

    /// Returns that `tag`, the first by its id of those on the card that say so, says that nobody accepts it, and since when, which stands at `place`: one before it was told in its stead until that was taken off.
    fn nobody_accepts(&self, tag: &TagId, place: &Place) -> (CardState, Since) {
        let needs = (self.untagged(Some(tag))).chain([Marked::Tagged(tag.clone())]);
        let since = self.in_its_column(needs, place);
        (CardState::NobodyAccepts(tag.clone()), since)
    }

    /// Returns the taking off of each tag of the policy that says that nobody accepts a card: of those before `tag` by their id, or of all where that is none.
    fn untagged(&self, tag: Option<&TagId>) -> impl Iterator<Item = Marked> {
        let bars = self.detail.bars.iter();
        let before = bars.filter(move |bar| tag.is_none_or(|tag| *bar < tag));
        before.cloned().map(Marked::Untagged)
    }

    /// Returns the putting on of the tag that was put on the card first of those that stand on it and say that nobody accepts it.
    fn first_bar(&self) -> Option<Marked> {
        let tagged = &self.logged.run.tagged;
        let bars = self.detail.bars.iter();
        let stand = bars.filter(|bar| tagged.contains_key(*bar));
        let put = stand.cloned().map(Marked::Tagged);
        put.min_by_key(|put| self.logged.marks.last(put))
    }
}
