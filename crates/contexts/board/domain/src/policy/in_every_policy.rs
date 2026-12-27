// SPDX-License-Identifier: Apache-2.0
//! The two tags that every policy declares so that a card's turns can be stopped, [`PAUSED`] and [`QUARANTINED`], and what the board refuses in a policy that lacks one of them or weakens it, as law 18 states it: one judgement, over a table of the two that holds what differs.

use wire::policy::{Hold, PAUSED, Policy, PolicyFile, QUARANTINED, Setter, Stops, Tag};
use wire::{Location, Problem};

/// A tag that every policy declares with a hold of turns: its name, whom it may name to set it, and what is said where a policy lacks it or weakens it.
struct InEveryPolicy {
    /// The tag's name.
    name: &'static str,
    /// Whom its `set_by` may name.
    settable: Settable,
    /// What is said of a policy that declares no such tag.
    undeclared: &'static str,
    /// What is said of a `set_by` that names someone whom it may not.
    set_by: &'static str,
    /// What is said of a hold of writes or of landing, or none.
    not_turns: &'static str,
    /// Why it declares no group and no effect that takes one value: such a key can clash with another tag on a card.
    clashes: &'static str,
    /// Why it declares no scope and no requirement: they clash with no tag, and the tag is its hold alone.
    only_its_hold: &'static str,
}

/// Whom a tag's `set_by` may name.
#[derive(Clone, Copy)]
enum Settable {
    /// Actors, and no kind of session.
    ByActors,
    /// No one, so that an engineer alone sets the tag.
    ByNoOne,
}

impl Settable {
    /// Returns whether a `set_by` may name `setter`.
    const fn admits(self, setter: &Setter) -> bool {
        match (self, setter) {
            (Self::ByActors, Setter::Actor(_)) => true,
            (Self::ByActors, Setter::Kind(_))
            | (Self::ByNoOne, Setter::Actor(_) | Setter::Kind(_)) => false,
        }
    }
}

/// The tags that every policy declares with a hold of turns, in the order in which their problems are said.
const IN_EVERY_POLICY: [InEveryPolicy; 2] = [
    InEveryPolicy {
        name: PAUSED,
        settable: Settable::ByActors,
        undeclared: "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.",
        set_by: "A kind of session may set the tag `paused`, and no agent lifts it: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.",
        not_turns: "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.",
        clashes: "it declares no group and no route, type, acceptance or runner, so that a person can put it on every card",
        only_its_hold: "it declares no scope and no requirement, since a pause is its hold and nothing else",
    },
    InEveryPolicy {
        name: QUARANTINED,
        settable: Settable::ByNoOne,
        undeclared: "`tags.toml` declares no tag `quarantined`, and every policy declares it, so that an engineer can put aside a card whose work looks wrong: add `[tag.quarantined]`, with its `means` and `hold = { what = \"turns\" }`.",
        set_by: "The tag `quarantined` names who may set it, and only an engineer adds it or removes it: take `set_by` out of `[tag.quarantined]` in `tags.toml`.",
        not_turns: "The tag `quarantined` does not hold turns, and it is what stops the turns of a card whose work looks wrong: write `hold = { what = \"turns\" }` under `[tag.quarantined]` in `tags.toml`.",
        clashes: "it declares no group and no route, type, acceptance or runner, so that an engineer can put it on every card",
        only_its_hold: "it declares no scope and no requirement, since a quarantine is its hold and nothing else",
    },
];

/// Returns the problems of the two tags that every policy declares with a hold of turns: those of [`PAUSED`], and then those of [`QUARANTINED`], each as [`InEveryPolicy::problems`] says.
pub(super) fn problems(policy: &Policy) -> Vec<Problem> {
    IN_EVERY_POLICY
        .iter()
        .flat_map(|tag| tag.problems(policy))
        .collect()
}

impl InEveryPolicy {
    /// Returns the problem of the tag at `key` below it, or at the tag itself where that is none, saying `message`.
    fn problem(&self, key: Option<&str>, message: &str) -> Problem {
        let steps: Vec<&str> = ["tag", self.name].into_iter().chain(key).collect();
        Problem::new(PolicyFile::Tags.name(), Location::value(&steps), message)
    }

    /// Returns the problem of a tag that declares the key `key`, its group or an effect but its hold, for the reason `why`.
    fn beside(&self, key: &str, why: &str) -> Problem {
        let name = self.name;
        self.problem(
            Some(key),
            &format!(
                "The tag `{name}` declares `{key}`, and {why}: take `{key}` out of `[tag.{name}]` in `tags.toml`."
            ),
        )
    }

    /// Returns the problems of the tag: one at the tag where the policy declares none; else, in the order of the keys in `tags.toml`, one at each of its `group`, `route`, `type`, `accept`, `runner`, `scope` and `require` that it declares, one at its `set_by` where that names someone whom it may not, however many, and one at its `hold` where it has none, or one of writes or of landing. Its `means`, and whoever its `set_by` may name, are no problem.
    fn problems(&self, policy: &Policy) -> Vec<Problem> {
        let declared = policy
            .tags
            .tag
            .iter()
            .find(|(name, _)| name.as_str() == self.name);
        let Some((_, tag)) = declared else {
            return vec![self.problem(None, self.undeclared)];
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
        let set_by_others = set_by.iter().any(|setter| !self.settable.admits(setter));
        let holds_turns = match hold {
            Some(Hold { what: Stops::Turns }) => true,
            Some(Hold {
                what: Stops::Writes | Stops::Landing,
            })
            | None => false,
        };
        [
            group.is_some().then(|| self.beside("group", self.clashes)),
            set_by_others.then(|| self.problem(Some("set_by"), self.set_by)),
            route.is_some().then(|| self.beside("route", self.clashes)),
            card_type
                .is_some()
                .then(|| self.beside("type", self.clashes)),
            accept
                .is_some()
                .then(|| self.beside("accept", self.clashes)),
            (!holds_turns).then(|| self.problem(Some("hold"), self.not_turns)),
            runner
                .is_some()
                .then(|| self.beside("runner", self.clashes)),
            scope
                .is_some()
                .then(|| self.beside("scope", self.only_its_hold)),
            (!require.is_empty()).then(|| self.beside("require", self.only_its_hold)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
