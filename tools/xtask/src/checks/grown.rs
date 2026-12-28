// SPDX-License-Identifier: Apache-2.0
//! The published shapes, which only grow: a program that was written to read an answer reads the answer of a newer one.
//!
//! Each schema is compared with the one that it was where the change starts. Each field stays, with its type, and stays required where it was, so that a program that reads the older shape reads the newer one. A type that was published requires no field that it did not, so that a program that writes the older shape writes what the newer one accepts; a type that is new requires what it likes. Each known value of an open set stays, and each published permission with what is said of it, as any of either may be added. What an answer can be besides may be narrowed, and never widened. A reference is read as what it names, in the file or in another contract of the folder, on each side alike, so that a reference to an equal schema is no change. A document that states endpoints is no schema, and is compared as [`endpoints`] says: an endpoint may be added, and an optional parameter in the query of a published one, and what its caller relies on stays. A change that means to alter a shape says so, for each file, in a `Shape-Change` trailer of its own commits. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::checks::change::Change;
use crate::checks::tree::there;
use crate::finding::{Failure, Finding};
use crate::registry;
use crate::tool::unreadable;

use compare::{Sides, compare};
use references::{Folder, Place, unread};

mod compare;
mod endpoints;
mod references;

/// The folder of the published schemas.
const SCHEMAS: &str = "contracts/";

/// What a change of a shape breaks: the programs that read the older shape, and those that write it; and what a change of an endpoint breaks: the programs that call it.
#[derive(Default)]
struct Broken {
    /// How a value of the newer shape may be none that a reader of the older one knows.
    reads: Vec<String>,
    /// How a value that a writer of the older shape writes may be one that the newer one refuses.
    writes: Vec<String>,
    /// How a published endpoint, or what the document says beside it, is no longer what a caller was told.
    calls: Vec<String>,
    /// Where the check cannot compare the two shapes, since it would read a reference in a file that is not its own.
    uncompared: Vec<String>,
}

/// What to do where the check cannot compare a shape.
const UNCOMPARED: &str = "Write the keyword inside the schema that the reference names, or name its file in each reference inside it, so that each reference is read in the file that holds it.";

/// The trailer by which a change says that it means to alter a file's shape.
pub(crate) const TRAILER: &str = "Shape-Change";

/// Returns a finding for each way in which a schema no longer says what it did.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let change = Change::of(root)?;
    let read = |text: Option<String>| serde_json::from_str::<Value>(&text?).ok();
    let (mut was, mut is) = (Folder::new(), Folder::new());
    for path in change.held(SCHEMAS)? {
        let file = path.strip_prefix(SCHEMAS).unwrap_or(&path).to_owned();
        if let Some(schema) = read(change.before(&path)?) {
            was.insert(file, schema);
        }
    }
    for path in change
        .files(&[SCHEMAS])?
        .into_iter()
        .chain(change.held(SCHEMAS)?)
    {
        let file = path.strip_prefix(SCHEMAS).unwrap_or(&path).to_owned();
        let at = root.join(&path);
        if !there(&at, &path)?.is_some_and(|there| there.is_file()) {
            continue;
        }
        let text = std::fs::read(at).map_err(|error| unreadable(&path, &error))?;
        if let Ok(schema) = serde_json::from_slice(&text) {
            is.insert(file, schema);
        }
    }
    let mut findings = Vec::new();
    let files: BTreeSet<&String> = was.keys().chain(is.keys()).collect();
    for file in files {
        let path = format!("{SCHEMAS}{file}");
        let mut sides = Sides {
            file,
            was: &was,
            is: &is,
            met: BTreeSet::new(),
            broken: Broken::default(),
        };
        match (was.get(file), is.get(file)) {
            (Some(old), Some(new)) if endpoints::states(old) => {
                endpoints::compare(old, new, &mut sides);
            }
            (Some(old), Some(new)) => compare(
                Place { value: old, file },
                Place { value: new, file },
                "the shape",
                &mut sides,
            ),
            (Some(_), None) => sides
                .broken
                .reads
                .push("the schema is gone, or is no JSON".to_owned()),
            // A contract that the change adds has no older side, so each place in it that the check cannot follow is refused here.
            (None, Some(new)) => {
                let found = if endpoints::states(new) {
                    endpoints::unread(new, file, "the document", &is)
                } else {
                    unread(new, file, "the shape", &is)
                };
                sides.broken.uncompared.extend(found);
            }
            (None, None) => {}
        }
        findings.extend(reported(&path, sides.broken, &change)?);
    }
    Ok(findings)
}

/// Returns the findings of OUT-003 that `broken` holds for the contract at `path`, a loss with the rule's own fix, or none where a commit of `change` says that it means them.
fn reported(path: &str, broken: Broken, change: &Change) -> Result<Vec<Finding>, Failure> {
    let Broken {
        reads,
        writes,
        calls,
        uncompared,
    } = broken;
    let kinds = [&reads, &writes, &calls, &uncompared];
    if kinds.iter().any(|kind| !kind.is_empty()) && change.says(TRAILER, path)? {
        return Ok(Vec::new());
    }
    let lost = registry::fix("OUT-003")?;
    let finding = |message: String, fix: &str| Finding {
        path: path.to_owned(),
        line: 1,
        rule: "OUT-003".to_owned(),
        message,
        fix: fix.to_owned(),
    };
    let reads = reads
        .into_iter()
        .map(|what| format!("A program that reads the older shape cannot read this one: {what}."));
    let writes = writes.into_iter().map(|what| {
        format!("A program that writes the older shape writes what this one refuses: {what}.")
    });
    let calls = calls.into_iter().map(|what| {
        format!("A published endpoint, or what its document says beside it, is not as it was published: {what}.")
    });
    let uncompared = uncompared.into_iter().map(|what| {
        finding(
            format!("This check cannot compare the shape: {what}."),
            UNCOMPARED,
        )
    });
    Ok(reads
        .chain(writes)
        .chain(calls)
        .map(|message| finding(message, &lost))
        .chain(uncompared)
        .collect())
}
