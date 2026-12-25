// SPDX-License-Identifier: Apache-2.0
//! `GUIDE-001`: what a guide names is there. Every link leads to a file or folder that git holds, inside the repository; every rule id is one of `rules.toml`, and every design rule's one that the design system's index lists; every hub is reached from the root's by links.

use std::collections::BTreeSet;
use std::path::Path;

use super::{Kind, Tree, finding, folder_of, hub_of, markdown};
use crate::finding::{Failure, Finding};
use crate::registry::design;

/// The rule.
const RULE: &str = "GUIDE-001";

/// The file that lists the rules, from the root.
const RULES: &str = "tools/xtask/rules.toml";

/// Returns a finding for each link that leads nowhere or outside, each rule id that is no rule, and each hub that no link reaches.
pub(super) fn check(root: &Path, tree: &Tree) -> Result<Vec<Finding>, Failure> {
    let text = std::fs::read_to_string(root.join(RULES)).map_err(|error| {
        Failure::new(
            "xtask",
            &format!("`{RULES}` cannot be read: {error}"),
            "correct the file",
        )
    })?;
    let rules: toml::Table = toml::from_str(&text).map_err(|error| {
        Failure::new(
            "xtask",
            &format!("`{RULES}` cannot be read: {error}"),
            "correct the file",
        )
    })?;
    let families: BTreeSet<&str> = rules
        .keys()
        .filter_map(|key| Some(key.split_once('-')?.0))
        .collect();
    let designs = design::rules(root);
    let mut found = Vec::new();
    let mut reached = BTreeSet::new();
    for guide in &tree.guides {
        let read = markdown::read(&guide.text);
        let from = folder_of(&guide.path);
        for (target, line) in &read.links {
            let Some(path) = local(target) else { continue };
            match resolve(&from, path) {
                None => found.push(finding(
                    RULE,
                    &guide.path,
                    *line,
                    &format!("The link `{target}` leads outside the repository."),
                    "Link a file of the repository, or a page by its whole address.",
                )),
                Some(path) if tree.holds(&path) || tree.folder(&path) => {
                    if guide.kind == Kind::Hub {
                        let hub = if tree.holds(&path) {
                            path
                        } else {
                            hub_of(&path)
                        };
                        reached.insert(hub);
                    }
                }
                Some(_) => found.push(finding(
                    RULE,
                    &guide.path,
                    *line,
                    &format!("The link `{target}` leads to nothing that git holds."),
                    "Link the file where it is now, or take the link out.",
                )),
            }
        }
        if guide.kind == Kind::Top {
            continue;
        }
        let texts = read.words.iter().chain(&read.code);
        for (text, line) in texts {
            // An id is held only where its family is one of a rule's, so that `SHA-256` stays a word.
            let ours = |id: &&str| {
                id.split_once('-')
                    .is_some_and(|(family, _)| families.contains(family))
            };
            for id in ids(text).filter(ours).filter(|id| !rules.contains_key(*id)) {
                found.push(finding(
                    RULE,
                    &guide.path,
                    *line,
                    &format!("`{id}` is no rule of `{RULES}`."),
                    "Name a rule that `cargo xtask explain` answers for.",
                ));
            }
            found.extend(unlisted(&guide.path, *line, text, &designs));
        }
    }
    if tree.has_hub(".") {
        found.extend(unreached(tree, &reached));
    }
    Ok(found)
}

/// Returns a finding for each design rule that `text`, the line `line` of the guide at `path`, names and the design system's index does not list, or that it names where the checkout holds no index.
fn unlisted(
    path: &str,
    line: u32,
    text: &str,
    designs: &Result<Vec<design::Rule>, String>,
) -> Vec<Finding> {
    let mut found = Vec::new();
    for id in words(text).filter(|word| design::is_id(word)) {
        let (message, fix) = match designs {
            Ok(rules) if rules.iter().any(|rule| rule.id == id) => continue,
            Ok(_) => (
                format!("`{id}` is no design rule of `{}`.", design::INDEX),
                "Name a design rule that the index lists: `cargo xtask explain` lists them.",
            ),
            Err(why) => (
                format!("`{id}` names a design rule, and {why}."),
                design::FIX,
            ),
        };
        found.push(finding(RULE, path, line, &message, fix));
    }
    found
}

/// Returns a finding for each hub that is not reached from the root's by links between hubs.
fn unreached(tree: &Tree, linked: &BTreeSet<String>) -> Vec<Finding> {
    // Only a link from a hub that is itself reached counts, so the walk starts at the root.
    let mut reached = BTreeSet::from([hub_of(".")]);
    loop {
        let more: Vec<String> = tree
            .hubs()
            .filter(|hub| reached.contains(&hub.path))
            .flat_map(|hub| {
                let from = folder_of(&hub.path);
                markdown::read(&hub.text)
                    .links
                    .into_iter()
                    .filter_map(move |(target, _)| resolve(&from, local(&target)?))
            })
            .map(|path| {
                if tree.holds(&path) {
                    path
                } else {
                    hub_of(&path)
                }
            })
            .filter(|path| linked.contains(path) && !reached.contains(path))
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    let lost = tree.hubs().filter(|hub| !reached.contains(&hub.path));
    lost.map(|hub| {
        finding(
            RULE,
            &hub.path,
            1,
            "No link reaches this hub from the root's, hub by hub.",
            "Link it from the hub of the folder above it: `cargo xtask gen` writes that hub's map.",
        )
    })
    .collect()
}

/// Returns the path that a link names inside the repository, without its anchor, or nothing where it is an address, an anchor alone, or empty.
fn local(target: &str) -> Option<&str> {
    if target.contains("://") || target.starts_with("mailto:") || target.starts_with('#') {
        return None;
    }
    let path = target.split('#').next()?;
    (!path.is_empty()).then_some(path)
}

/// Returns the path from the root that `path`, written in the folder `from`, names, or nothing where it leads outside.
fn resolve(from: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = if from == "." || path.starts_with('/') {
        Vec::new()
    } else {
        from.split('/').collect()
    };
    for part in path.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    })
}

/// Returns each word of `text`: its letters, digits and dashes.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '-'))
}

/// Returns each word of `text` that has a rule id's form: two to eight capitals, a dash and three digits.
fn ids(text: &str) -> impl Iterator<Item = &str> {
    words(text).filter(|word| {
        word.split_once('-').is_some_and(|(family, number)| {
            (2..=8).contains(&family.len())
                && family.chars().all(|letter| letter.is_ascii_uppercase())
                && number.len() == 3
                && number.chars().all(|digit| digit.is_ascii_digit())
        })
    })
}
