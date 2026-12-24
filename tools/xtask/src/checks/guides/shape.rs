// SPDX-License-Identifier: Apache-2.0
//! `GUIDE-003` and `GUIDE-009`: a hub where one is owed, in its form, with the lines that `gen` writes, and no `CLAUDE.md` beside it.

use std::path::Path;

use super::hubs::{self, BEGIN, END};
use super::{HUB, SETTINGS, Tree, finding, folder_of, hub_of, markdown};
use crate::finding::{Failure, Finding};
use crate::registry;

/// The rule of a hub's form.
const RULE: &str = "GUIDE-003";

/// Returns a finding for each owed hub that is missing, each hub out of its form, and each `CLAUDE.md` beside a hub.
pub(super) fn check(root: &Path, tree: &Tree) -> Result<Vec<Finding>, Failure> {
    let settings = &tree.settings.hubs;
    let mut found = Vec::new();
    for folder in settings.owed.iter().filter(|folder| !tree.has_hub(folder)) {
        let what = format!("The folder `{folder}` owes a hub, and has none.");
        found.push(finding(
            RULE,
            &hub_of(folder),
            1,
            &what,
            "Write it, in the form of the other hubs, and run `cargo xtask gen`.",
        ));
    }
    for hub in tree.hubs() {
        let read = markdown::read(&hub.text);
        let folder = folder_of(&hub.path);
        found.extend(sections(&hub.path, &read.headings, &settings.sections));
        let speaks = read
            .headings
            .iter()
            .any(|(level, words, _)| *level == 2 && words == "Language");
        if !speaks && settings.owed.contains(&folder) {
            let what = format!(
                "The hub has no `## Language`, which a hub that `{SETTINGS}` owes carries."
            );
            found.push(finding(
                RULE,
                &hub.path,
                1,
                &what,
                "Say under `## Language` the words that the part owns, reads and never says.",
            ));
        }
        for (html, line) in read
            .html
            .iter()
            .filter(|(html, _)| ![BEGIN, END].contains(&html.trim()))
        {
            let what = format!("The hub holds raw HTML, `{}`.", html.trim());
            found.push(finding(
                RULE,
                &hub.path,
                *line,
                &what,
                "Say it in Markdown.",
            ));
        }
        match hubs::render(root, tree, &folder, &hub.text)? {
            Ok(text) if text == hub.text => {}
            Ok(_) => found.push(finding(
                RULE,
                &hub.path,
                1,
                "The hub's first line or its map is not what `cargo xtask gen` writes.",
                "Change what the line is taken from, never the hub's generated lines, and run `cargo xtask gen`.",
            )),
            Err(misplaced) => found.push(finding(
                RULE,
                &misplaced.path,
                misplaced.line,
                &misplaced.what,
                misplaced.fix,
            )),
        }
        let beside = hub.path.replace(HUB, "CLAUDE.md");
        if tree.holds(&beside) {
            found.push(finding(
                "GUIDE-009",
                &beside,
                1,
                "A `CLAUDE.md` stands beside a hub, so an agent reads two guides for one folder.",
                &registry::fix("GUIDE-009")?,
            ));
        }
    }
    Ok(found)
}

/// Returns a finding for each heading of the hub at `path` that is a title, no section of a hub, or out of their order.
fn sections(path: &str, headings: &[(u8, String, u32)], sections: &[String]) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut last = None;
    for (level, words, line) in headings {
        let at = sections.iter().position(|section| section == words);
        let what = match (level, at) {
            (1, _) => format!(
                "`# {words}` is a title, and a hub has none: its first line says what its folder holds."
            ),
            (2, None) => format!(
                "`## {words}` is no section of a hub: they are {}.",
                sections.join(", ")
            ),
            (2, Some(at)) if last == Some(at) => {
                format!("`## {words}` stands twice, and a section stands once.")
            }
            (2, Some(at)) if last.is_some_and(|last| at < last) => format!(
                "`## {words}` stands after a section that follows it: the order is {}.",
                sections.join(", ")
            ),
            (2, Some(at)) => {
                last = Some(at);
                continue;
            }
            _ => continue,
        };
        found.push(finding(
            RULE,
            path,
            *line,
            &what,
            "Put what it holds under the sections of a hub, in their order.",
        ));
    }
    found
}
