// SPDX-License-Identifier: Apache-2.0
//! The scopes of a judged rule: what of the tree a model is asked the rule of, through perch, as advice that gates nothing. An entry of `rules.toml` states them in perch's own words, and `gen` writes a rule file of perch's from each.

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
    /// What the model is shown beside a test or a file, such as the `calls` that it makes.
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
