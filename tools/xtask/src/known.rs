// SPDX-License-Identifier: Apache-2.0
//! The findings that the repository knows of and has not mended: `known.toml`. The list only shrinks: an entry is added, or its count raised, only with a trailer that says why, and one that covers less than it says is a finding.
//!
//! The rule is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::path::Path;

use serde::Deserialize;

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};
use crate::tool::{malformed, unreadable};

/// The list's file, from the root.
const FILE: &str = "known.toml";

/// The trailer that says why an entry is added.
pub(crate) const TRAILER: &str = "Known-Finding";

/// What opens the rule of an entry that the render counts, the program `ui/tools/render.ts`: it names faults of the design system's boards, which a browser alone shows and no check meets. The render holds them back, and refuses such an entry that names more than there is; whether the change said why it added one is judged here, as of any other.
const RENDER: &str = "render/";

/// Whether the run could meet every finding that the list names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Run {
    /// Every check ran, and each could judge.
    Whole,
    /// A check was left out, or could not judge.
    Part,
}

/// The whole file.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Known {
    /// Its entries.
    #[serde(default)]
    known: Vec<Entry>,
}

/// The findings of one rule in one file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// The rule, as a finding names it.
    rule: String,
    /// The file.
    path: String,
    /// How many there are.
    count: usize,
    /// Why they stand.
    #[serde(rename = "reason")]
    _reason: String,
}

/// Takes out of `findings` those that the list names, and adds one for each entry that covers less than it says, where the run was whole and the entry is not the render's ([`RENDER`]), or that the change adds without saying why.
pub(crate) fn settle(root: &Path, findings: &mut Vec<Finding>, run: Run) -> Result<(), Failure> {
    let text = match std::fs::read_to_string(root.join(FILE)) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(unreadable(FILE, &error)),
    };
    let entries = read(&text)?;
    if entries.is_empty() {
        return Ok(());
    }
    let change = Change::of(root)?;
    let before = change
        .before(FILE)?
        .map_or(Ok(Vec::new()), |text| read(&text))?;
    let mut faults = Vec::new();
    let fault = |message: String, fix: String| Finding {
        path: FILE.to_owned(),
        line: 1,
        rule: "KNOWN-001".to_owned(),
        message,
        fix,
    };
    for entry in &entries {
        let Entry {
            rule, path, count, ..
        } = entry;
        let named = |one: &Finding| one.rule == *rule && one.path == *path;
        let met = findings.iter().filter(|one| named(one)).count();
        // More than it names is a new one among them, and no one can say which.
        if met <= *count {
            findings.retain(|one| !named(one));
        }
        if met < *count && run == Run::Whole && !rule.starts_with(RENDER) {
            let fix = if met == 0 {
                "Take the entry out.".to_owned()
            } else {
                format!("Set its `count` to {met}.")
            };
            let what =
                format!("The entry of `{rule}` in `{path}` names {count}, and there are {met}.");
            faults.push(fault(what, fix));
        }
        let was = before
            .iter()
            .filter(|was| was.rule == *rule && was.path == *path);
        let id = format!("{rule} {path}");
        if was.map(|was| was.count).sum::<usize>() < *count && !change.says(TRAILER, &id)? {
            let what = format!(
                "The change adds to the known findings of `{rule}` in `{path}`, and no commit of it says why."
            );
            let fix = format!(
                "Mend the finding, or end a commit's message with `{TRAILER}: {id} <reason>`."
            );
            faults.push(fault(what, fix));
        }
    }
    findings.extend(faults);
    Ok(())
}

/// Returns the entries that `text` lists, or the failure of a list that is not of its form.
fn read(text: &str) -> Result<Vec<Entry>, Failure> {
    let fix = "correct the file, whose comments say its form";
    let known: Known = toml::from_str(text).map_err(|error| malformed(FILE, &error, fix))?;
    Ok(known.known)
}
