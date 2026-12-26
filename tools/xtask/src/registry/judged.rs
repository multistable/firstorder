// SPDX-License-Identifier: Apache-2.0
//! The scopes of a judged rule: what of the tree a model is asked the rule of, through perch, as advice that gates nothing. An entry of `rules.toml` states them in perch's own words, and `gen` writes a rule file of perch's from each.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The folder of the rule files, from the root, where perch looks for them.
pub(crate) const FOLDER: &str = ".perch/rules/";

/// One scope, which perch asks as one rule. Each field is perch's, by perch's name for it, and is handed on as it stands.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scope {
    /// What is judged one at a time: a `test`, a `method` or a `file`.
    pub(crate) each: String,
    /// The files whose tests, methods or text are judged, as a glob from the root.
    #[serde(rename = "where")]
    pub(crate) files: String,
    /// What the model is shown beside a test or a file, such as the `calls` that it makes. A scope of methods states none, since perch shows each with its callers and what it calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sees: Option<String>,
    /// The page that the model is shown beside each, from the root. It names the scope where the rule has several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) context: Option<String>,
}

impl Scope {
    /// Returns what the scope judges, as a clause: `each test of <glob>, with its calls`.
    pub(crate) fn said(&self) -> String {
        let sees = self.sees.iter().map(|sees| format!("its {sees}"));
        let page = self.context.iter().map(|page| format!("`{page}`"));
        let beside: Vec<String> = sees.chain(page).collect();
        let judged = format!("each {} of `{}`", self.each, self.files);
        if beside.is_empty() {
            judged
        } else {
            format!("{judged}, with {}", beside.join(" and "))
        }
    }
}

/// Returns the name of each scope of the rule `id`, in their order, by which perch reports it: the rule's id where it has one scope, and else the id, a dot and the stem of the scope's page, as `WORD-004.board`.
pub(crate) fn names(id: &str, scopes: &[Scope]) -> Vec<String> {
    let stem = |scope: &Scope| {
        let page = scope.context.as_deref().map(Path::new);
        let stem = page.and_then(Path::file_stem).unwrap_or_default();
        stem.to_string_lossy().into_owned()
    };
    match scopes {
        [_] => vec![id.to_owned()],
        several => several
            .iter()
            .map(|scope| format!("{id}.{}", stem(scope)))
            .collect(),
    }
}

/// Returns the rule file of each scope of the rule `id`, from the root, in their order: what holds a judged rule.
pub(crate) fn paths(id: &str, scopes: &[Scope]) -> Vec<String> {
    let names = names(id, scopes).into_iter();
    names.map(|name| format!("{FOLDER}{name}.yaml")).collect()
}

/// Returns why the entry of the judged rule `id`, with these scopes and these lints `shown`, is refused, or none where it is fit: a judged rule is held by no lint; perch takes each of its scopes; and `gen` writes each to a file of its own.
pub(super) fn unfit(id: &str, scopes: &[Scope], shown: &[String]) -> Option<String> {
    if !shown.is_empty() {
        return Some(format!(
            "`{id}` states both `shown` and `judged`: `shown` names the lints that hold a rule, and no lint holds a judged one"
        ));
    }
    if scopes
        .iter()
        .any(|scope| scope.each == "method" && scope.sees.is_some())
    {
        return Some(format!(
            "a scope of `{id}` states `sees` beside `each = \"method\"`, which perch refuses: it always shows a method with its callers and what it calls, so the scope states no `sees`"
        ));
    }
    let names = names(id, scopes);
    let apart: BTreeSet<&String> = names.iter().collect();
    (apart.len() < names.len()).then(|| {
        format!("two scopes of `{id}` have one name: where a rule has several, each states a `context` of its own, which names it")
    })
}
