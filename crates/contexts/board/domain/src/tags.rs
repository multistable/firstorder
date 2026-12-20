// SPDX-License-Identifier: Apache-2.0
//! A card's tags as the rules read them: the tags in effect, and whether two declared tags may stand on one card.
//!
//! Every rule that reads what a card's tags declare reads it through [`in_effect`], so that a tag added while plain gives no effect anywhere; and every rule that asks whether two declared tags may stand together asks [`disagreement`].

use wire::board::{TagAdded, TagName};
use wire::policy::GroupName;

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

/// What two declared tags disagree over, so that one card does not carry both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Disagreement {
    /// Both are of this group, and a card carries one tag of a group at most.
    Group(GroupName),
    /// They give two values of this effect, which takes one value on a card.
    Value(OneValue),
}

/// An effect that takes one value on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OneValue {
    /// Whom the cards that a tag brings go to.
    Route,
    /// The type of card that a tag gives, with its word on the gate.
    Type,
    /// Who may accept a card.
    Accept,
    /// How a card's turns run.
    Runner,
}

impl OneValue {
    /// Every effect that takes one value, in the order in which [`disagreement`] asks of them.
    pub const ALL: [Self; 4] = [Self::Route, Self::Type, Self::Accept, Self::Runner];

    /// Returns the effect's name, as the policy's file writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Route => "route",
            Self::Type => "type",
            Self::Accept => "accept",
            Self::Runner => "runner",
        }
    }

    /// Returns whether `one` and `other` both give this effect, and give it two values.
    fn differs(self, one: &Declared, other: &Declared) -> bool {
        /// Returns whether both give a value, and the two differ.
        fn differ<T: PartialEq>(one: Option<&T>, other: Option<&T>) -> bool {
            one.zip(other).is_some_and(|(one, other)| one != other)
        }
        match self {
            Self::Route => differ(one.route.as_ref(), other.route.as_ref()),
            Self::Type => differ(one.card_type.as_ref(), other.card_type.as_ref()),
            Self::Accept => differ(one.acceptance.as_ref(), other.acceptance.as_ref()),
            Self::Runner => differ(one.runner.as_ref(), other.runner.as_ref()),
        }
    }
}

/// Returns what `one` and `other`, two declared tags, disagree over, so that a card does not carry both: their group, where both are of one; else the first effect of [`OneValue::ALL`] that both give, and give two values of. Absent where one card may carry both, as it may where either says nothing of an effect.
#[must_use]
pub fn disagreement(one: &Declared, other: &Declared) -> Option<Disagreement> {
    if let Some(group) = one
        .group
        .as_ref()
        .filter(|group| other.group.as_ref() == Some(*group))
    {
        return Some(Disagreement::Group(group.clone()));
    }
    OneValue::ALL
        .into_iter()
        .find(|effect| effect.differs(one, other))
        .map(Disagreement::Value)
}
