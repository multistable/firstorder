// SPDX-License-Identifier: Apache-2.0
//! The tag that every policy declares so that a card's turns can be stopped, and what the board refuses in a policy that lacks it or weakens it, as law 18 states it.

use wire::policy::{Hold, PAUSED, Policy, PolicyFile, Setter, Stops, Tag};
use wire::{Location, Problem};

/// What is said of a policy that declares no tag [`PAUSED`].
const UNDECLARED: &str = "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What is said of a tag [`PAUSED`] that a kind of session sets.
const SET_BY_A_KIND: &str = "A kind of session may set the tag `paused`, and no agent lifts it: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.";

/// What is said of a tag [`PAUSED`] whose hold is of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.";

/// Why the tag [`PAUSED`] declares no group and no effect that takes one value: such a key can clash with another tag on a card.
const CLASHES: &str = "it declares no group and no route, type, acceptance or runner, so that a person can put it on every card";

/// Why the tag [`PAUSED`] declares no scope and no requirement: they clash with no tag, and a pause is its hold alone.
const ONLY_ITS_HOLD: &str =
    "it declares no scope and no requirement, since a pause is its hold and nothing else";

/// A key of the tag [`PAUSED`] beside its hold, which it declares none of: its group, or an effect but its hold.
#[derive(Clone, Copy)]
enum Beside {
    /// `group`.
    Group,
    /// `route`.
    Route,
    /// `type`.
    Type,
    /// `accept`.
    Accept,
    /// `runner`.
    Runner,
    /// `scope`.
    Scope,
    /// `require`.
    Require,
}

impl Beside {
    /// The key, as `tags.toml` writes it.
    const fn key(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Route => "route",
            Self::Type => "type",
            Self::Accept => "accept",
            Self::Runner => "runner",
            Self::Scope => "scope",
            Self::Require => "require",
        }
    }

    /// Why the tag declares no such key.
    const fn why(self) -> &'static str {
        match self {
            Self::Group | Self::Route | Self::Type | Self::Accept | Self::Runner => CLASHES,
            Self::Scope | Self::Require => ONLY_ITS_HOLD,
        }
    }

    /// What is said of a tag [`PAUSED`] that declares this key.
    fn message(self) -> String {
        let (key, why) = (self.key(), self.why());
        format!(
            "The tag `paused` declares `{key}`, and {why}: take `{key}` out of `[tag.paused]` in `tags.toml`."
        )
    }
}

/// Returns the problems of the tag [`PAUSED`]: one at the tag where the policy declares none; else, in the order of the keys in `tags.toml`, one at each of its `group`, `route`, `type`, `accept`, `runner`, `scope` and `require` that it declares, one at its `set_by` where a kind of session is among its setters, however many, and one at its `hold` where it has none, or one of writes or of landing. Its `means`, and the actors of its `set_by`, are no problem.
pub(super) fn paused(policy: &Policy) -> Vec<Problem> {
    let problem = |key: &str, message: &str| {
        Problem::new(
            PolicyFile::Tags.name(),
            Location::value(&["tag", PAUSED, key]),
            message,
        )
    };
    let declared = policy
        .tags
        .tag
        .iter()
        .find(|(name, _)| name.as_str() == PAUSED);
    let Some((_, tag)) = declared else {
        return vec![Problem::new(
            PolicyFile::Tags.name(),
            Location::value(&["tag", PAUSED]),
            UNDECLARED,
        )];
    };
    let Tag {
        means: _,
        group,
        set_by,
        route,
        card_type,
        accept,
        hold,
        runner,
        scope,
        require,
    } = tag;
    let by_a_kind = set_by.iter().any(|setter| match setter {
        Setter::Kind(_) => true,
        Setter::Actor(_) => false,
    });
    let holds_turns = match hold {
        Some(Hold { what: Stops::Turns }) => true,
        Some(Hold {
            what: Stops::Writes | Stops::Landing,
        })
        | None => false,
    };
    let beside = |key: Beside, declares: bool| declares.then(|| problem(key.key(), &key.message()));
    [
        beside(Beside::Group, group.is_some()),
        by_a_kind.then(|| problem("set_by", SET_BY_A_KIND)),
        beside(Beside::Route, route.is_some()),
        beside(Beside::Type, card_type.is_some()),
        beside(Beside::Accept, accept.is_some()),
        (!holds_turns).then(|| problem("hold", NOT_TURNS)),
        beside(Beside::Runner, runner.is_some()),
        beside(Beside::Scope, scope.is_some()),
        beside(Beside::Require, !require.is_empty()),
    ]
    .into_iter()
    .flatten()
    .collect()
}
