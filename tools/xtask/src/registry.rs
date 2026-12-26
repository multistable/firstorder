// SPDX-License-Identifier: Apache-2.0
//! The repository's own rules, as `rules.toml` beside this crate lists them. The list is built into the tool, so that each of its findings can be explained wherever it runs. The design rules are no entries of it: [`design`] reads them from the checkout.
//!
//! What an entry holds is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde::de::Error as _;
use toml::Table;

use crate::finding::Failure;

pub(crate) mod design;
pub(crate) mod judged;

use judged::Scope;

/// The list's text.
const RULES: &str = include_str!("../rules.toml");

/// One rule.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    /// What holds, as a full sentence.
    pub(crate) rule: String,
    /// Why it holds, as a clause.
    pub(crate) because: String,
    /// What to do about a finding of it.
    pub(crate) fix: String,
    /// The files that hold it. A judged rule's entry states none: they are the files that `gen` writes from its scopes, as [`rules`] fills in.
    #[serde(default)]
    pub(crate) held: Vec<String>,
    /// The scopes of a judged rule, which a model is asked, as advice; none for a rule that a program holds.
    #[serde(default)]
    pub(crate) judged: Vec<Scope>,
    /// A planted fault that it must refuse; for a judged rule, the folder of its cases.
    pub(crate) case: String,
    /// The names that its findings carry where another tool's lint holds it.
    #[serde(default)]
    pub(crate) shown: Vec<String>,
    /// The number that it allows.
    pub(crate) most: Option<usize>,
    /// What breaks it and is not found.
    pub(crate) unseen: Option<String>,
}

impl Entry {
    /// Whether a finding named `code`, such as `clippy/unwrap_used`, is one of this rule's: a name that it lists, or one under a tool that it lists whole, as `zizmor/`.
    pub(crate) fn shows(&self, code: &str) -> bool {
        self.shown
            .iter()
            .any(|shown| shown == code || shown.ends_with('/') && code.starts_with(shown.as_str()))
    }
}

/// Returns every rule by its id, in the list's order, each with its number written out and with what holds it, or why the list cannot be read.
pub(crate) fn rules() -> Result<Vec<(String, Entry)>, toml::de::Error> {
    read(RULES)
}

/// Reads a list of rules, as [`rules`] returns it. An entry states either `held` or `judged`: one that states both, or neither, is refused, and so is a judged one two of whose scopes `gen` would write to one file.
pub(crate) fn read(list: &str) -> Result<Vec<(String, Entry)>, toml::de::Error> {
    let table: Table = toml::from_str(list)?;
    let entries = table.into_iter();
    entries
        .map(|(id, entry)| {
            let mut entry: Entry = entry.try_into()?;
            if let Some(most) = entry.most {
                entry.rule = entry.rule.replace("{most}", &most.to_string());
            }
            match (entry.held.is_empty(), entry.judged.is_empty()) {
                (false, true) => {}
                (true, false) => {
                    entry.held = judged::paths(&id, &entry.judged);
                    let apart: BTreeSet<&String> = entry.held.iter().collect();
                    if apart.len() < entry.held.len() {
                        let why = format!("two scopes of `{id}` have one name: where a rule has several, each states a `context` of its own, which names it");
                        return Err(toml::de::Error::custom(why));
                    }
                }
                (false, false) => {
                    let why = format!("`{id}` states both `held` and `judged`: a judged rule is held by the files that `gen` writes from its scopes, so its entry states `judged` alone");
                    return Err(toml::de::Error::custom(why));
                }
                (true, true) => {
                    let why = format!("`{id}` states neither `held` nor `judged`, so nothing holds it");
                    return Err(toml::de::Error::custom(why));
                }
            }
            Ok((id, entry))
        })
        .collect()
}

/// Returns the rule `id`, or the failure of a list that does not read or holds no such rule.
pub(crate) fn entry(id: &str) -> Result<Entry, Failure> {
    let rules = rules().map_err(|error| {
        let what = format!("`tools/xtask/rules.toml` does not read: {error}");
        Failure::new("xtask", &what, "correct it")
    })?;
    let entry = rules.into_iter().find(|(named, _)| named == id);
    entry.map(|(_, entry)| entry).ok_or_else(|| {
        let what = format!("`tools/xtask/rules.toml` holds no rule `{id}`");
        Failure::new("xtask", &what, "give it one")
    })
}

/// Returns the fix that the rule `id` gives, which a check of ours says with each of its findings, or the failure of a list that does not read or holds no such rule.
pub(crate) fn fix(id: &str) -> Result<String, Failure> {
    entry(id).map(|entry| entry.fix)
}

#[cfg(test)]
mod tests;
