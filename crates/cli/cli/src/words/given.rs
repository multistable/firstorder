// SPDX-License-Identifier: Apache-2.0
//! What a line gives after a command's own words, once its form has read it: what a leaf reads its words by place and its flags' values from.

use std::collections::{BTreeMap, BTreeSet};

use super::{Either, Flag};

/// What a line gives after a command's own words, as its form reads them: its words by place, in their order, each flag given with its value, each that a line may give again with every value that it was given, and each flag given alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Given<'a> {
    /// The words by place, in their order.
    pub(crate) places: Vec<&'a str>,
    /// Each flag given with its value.
    pub(crate) named: BTreeMap<&'a str, &'a str>,
    /// Each flag given that a line may give again, with each value that it was given, in their order.
    pub(crate) repeated: BTreeMap<&'a str, Vec<&'a str>>,
    /// Each flag given that takes no value.
    pub(crate) alone: BTreeSet<&'a str>,
}

impl<'a> Given<'a> {
    /// Returns the value that the line gave `flag`; none where it gave it none, and none of a flag that a line may give again, whose values are [`Given::values`]. The reader refused a line that left out a flag that its form requires, so a leaf that finds none of such a flag refuses through the one refusal of a line that its form does not take, [`Flag::left_out`]'s.
    pub(crate) fn value(&self, flag: &str) -> Option<&'a str> {
        self.named.get(flag).copied()
    }

    /// Returns each value that the line gave `flag`, which it may give again, in their order; none where it gave it none.
    pub(crate) fn values(&self, flag: &str) -> &[&'a str] {
        self.repeated.get(flag).map_or(&[], Vec::as_slice)
    }

    /// Returns whether the line gave `flag`, with a value, with several or alone.
    pub(super) fn gave(&self, flag: &str) -> bool {
        self.named.contains_key(flag)
            || self.repeated.contains_key(flag)
            || self.alone.contains(flag)
    }

    /// Keeps `value` as one that the line gave `flag`: beside those before it, where a line may give the flag again.
    pub(super) fn take(&mut self, flag: &Flag, value: &'a str) {
        if flag.is_repeated() {
            self.repeated.entry(flag.name).or_default().push(value);
        } else {
            self.named.insert(flag.name, value);
        }
    }

    /// Returns which flag of `either` the line gave, with its value; none where it gave neither, which the reader refused, as it refused a line that gave both.
    pub(crate) fn either(&self, either: Either) -> Option<Chosen<'a>> {
        self.value(either.one)
            .map(Chosen::One)
            .or_else(|| self.value(either.other).map(Chosen::Other))
    }

    /// Returns what the line gave with `value` given to `flag` too, in the place of any that it gave it.
    pub(crate) fn with(mut self, flag: &'a str, value: &'a str) -> Self {
        self.named.insert(flag, value);
        self
    }
}

/// Which flag of a form's either a line gave, with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen<'a> {
    /// The first of the two.
    One(&'a str),
    /// The other.
    Other(&'a str),
}

#[cfg(test)]
mod tests;
