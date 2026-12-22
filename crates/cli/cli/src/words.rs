// SPDX-License-Identifier: Apache-2.0
//! The one reader of the words that follow a command's own: words by place, then `--name value` pairs, each name once and from the command's closed list.

use std::collections::BTreeMap;
use std::ffi::OsString;

/// How many words a command takes by place, before its names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Places {
    /// Exactly this many.
    Exactly(usize),
    /// One or more: every word up to the first that is one of the command's names.
    OneOrMore,
}

/// What a command takes after its own words: its words by place, and then the names that it takes, each once and with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Form {
    /// How many words it takes by place.
    pub(crate) places: Places,
    /// Each name that it takes, as `--name`, which a value follows; any other word in a name's place is refused.
    pub(crate) names: &'static [&'static str],
}

impl Form {
    /// The form of a command that takes nothing after its words.
    pub(crate) const NOTHING: Self = Self {
        places: Places::Exactly(0),
        names: &[],
    };

    /// Returns whether a command of this form takes nothing after its own words.
    pub(crate) const fn takes_nothing(&self) -> bool {
        let none_by_place = match self.places {
            Places::Exactly(count) => count == 0,
            Places::OneOrMore => false,
        };
        none_by_place && self.names.is_empty()
    }
}

/// What a line gives after a command's own words, as its form reads them: its words by place, in their order, and each name given, with its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Given<'a> {
    /// The words by place, in their order.
    pub(crate) places: Vec<&'a str>,
    /// Each name given, with its value.
    pub(crate) named: BTreeMap<&'a str, &'a str>,
}

/// Returns what `words`, those after a command's own, give as `form` reads them; none where they give more or fewer words by place than it takes, a word in a name's place that is none of its names, a name twice or a name with no value, or a word that is no UTF-8 text.
pub(crate) fn read<'a>(form: &Form, words: &'a [OsString]) -> Option<Given<'a>> {
    let words: Vec<&str> = words
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<_>>()?;
    let end = match form.places {
        Places::Exactly(count) => count,
        Places::OneOrMore => words
            .iter()
            .position(|word| form.names.contains(word))
            .unwrap_or(words.len()),
    };
    let (places, pairs) = words.split_at_checked(end)?;
    if form.places == Places::OneOrMore && places.is_empty() {
        return None;
    }
    let mut named = BTreeMap::new();
    for pair in pairs.chunks(2) {
        let [name, value] = pair else {
            return None;
        };
        if !form.names.contains(name) || named.insert(*name, *value).is_some() {
            return None;
        }
    }
    Some(Given {
        places: places.to_vec(),
        named,
    })
}

#[cfg(test)]
mod tests;
