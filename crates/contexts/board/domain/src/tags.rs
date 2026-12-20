// SPDX-License-Identifier: Apache-2.0
//! A card's tags as the rules read them: the tags in effect, and whether two declared tags may stand on one card.
//!
//! Every rule that reads what a card's tags declare reads it through [`in_effect`], so that a tag added while plain gives no effect anywhere; and every rule that asks whether two declared tags may stand together asks [`disagreement`].

use std::collections::BTreeSet;

use wire::board::{TagAdded, TagName};
use wire::policy::Over;

use crate::given::{Declared, Given};

/// Returns the tags among `tags` that give a card their declared effects, each with its declaration: a tag that was declared when it was added, and is declared now. A tag added while plain keeps no effect when the policy declares it later, until an engineer adds it again; and a tag that the policy no longer declares gives none.
pub fn in_effect<'a, 'g>(
    tags: impl IntoIterator<Item = &'a TagAdded>,
    given: &'g Given,
) -> impl Iterator<Item = (&'a TagName, &'g Declared)> {
    tags.into_iter()
        .filter(|added| !added.plain)
        .filter_map(|added| {
            given
                .tags
                .get(&added.name)
                .map(|declared| (&added.name, declared))
        })
}

/// Every key that two declared tags may disagree over, in the order of the keys in `tags.toml`.
const KEYS: [Over; 5] = [
    Over::Group,
    Over::Route,
    Over::Type,
    Over::Accept,
    Over::Runner,
];

/// Returns every key that `one` and `other`, two declared tags, disagree over, so that a card does not carry both: their group, where both are of one, and each effect that takes one value on a card that both give, and give two values of; a type's value holds its word on the gate. Empty where a card may carry both, as it may where either says nothing of an effect. The set keeps the order of the keys in `tags.toml`, and a refusal names its first.
#[must_use]
pub fn disagreement(one: &Declared, other: &Declared) -> BTreeSet<Over> {
    KEYS.into_iter()
        .filter(|key| disagree_over(*key, one, other))
        .collect()
}

/// Returns whether `one` and `other` disagree over `key`.
fn disagree_over(key: Over, one: &Declared, other: &Declared) -> bool {
    /// Returns whether both give a value, and the two differ.
    fn differ<T: PartialEq>(one: Option<&T>, other: Option<&T>) -> bool {
        one.zip(other).is_some_and(|(one, other)| one != other)
    }
    match key {
        Over::Group => one.group.is_some() && one.group == other.group,
        Over::Route => differ(one.route.as_ref(), other.route.as_ref()),
        Over::Type => differ(one.card_type.as_ref(), other.card_type.as_ref()),
        Over::Accept => differ(one.acceptance.as_ref(), other.acceptance.as_ref()),
        Over::Runner => differ(one.runner.as_ref(), other.runner.as_ref()),
    }
}

/// Returns a key's name, as `tags.toml` writes it, for a refusal's sentence.
pub(crate) const fn key_name(key: Over) -> &'static str {
    match key {
        Over::Group => "group",
        Over::Route => "route",
        Over::Type => "type",
        Over::Accept => "accept",
        Over::Runner => "runner",
    }
}
