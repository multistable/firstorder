// SPDX-License-Identifier: Apache-2.0
//! `GUIDE-002`: what an agent reads stays short. Each hub within its class's lines and tokens, a hub that the change grew `headroom` percent under them, and the hubs from the root down to each within `chain` tokens.

use std::path::Path;

use super::markdown::{self, tokens};
use super::{Allowance, Guide, Tree, finding, folder_of, hub_of};
use crate::checks::change::Change;
use crate::finding::Finding;

/// The rule.
const RULE: &str = "GUIDE-002";

/// Returns a finding for each hub past its allowance, and each past the allowance of its chain.
pub(super) fn check(root: &Path, tree: &Tree) -> Vec<Finding> {
    let budget = &tree.settings.budget;
    // Where git cannot say the base, no hub is taken to have grown.
    let change = Change::of(root).ok();
    let mut found = Vec::new();
    for hub in tree.hubs() {
        let (class, allowance) = class(tree, hub);
        let grew = change
            .as_ref()
            .and_then(|change| change.before(&hub.path).ok())
            .is_some_and(|before| {
                before.is_none_or(|before| hub.text.chars().count() > before.chars().count())
            });
        let share = if grew {
            100 - budget.headroom.min(100)
        } else {
            100
        };
        let (lines, words) = (
            allowance.lines * share / 100,
            allowance.tokens * share / 100,
        );
        let (has, holds) = (hub.text.lines().count(), tokens(&hub.text));
        if has > lines || holds > words {
            let grown = if grew {
                ", less the room that a hub that the change grew keeps"
            } else {
                ""
            };
            let what = format!(
                "The hub holds {has} lines and {holds} tokens, and {class} holds {lines} and {words}{grown}."
            );
            found.push(finding(
                RULE,
                &hub.path,
                1,
                &what,
                "Cut it: say each thing once, here or where it is held, and link the rest.",
            ));
        }
        let chain: usize = above(&hub.path)
            .filter_map(|path| tree.hubs().find(|one| one.path == path))
            .map(|one| tokens(&one.text))
            .sum();
        if chain > budget.chain {
            let what = format!(
                "The hubs from the root down to this one hold {chain} tokens together, and a chain holds {}.",
                budget.chain
            );
            found.push(finding(
                RULE,
                &hub.path,
                1,
                &what,
                "Cut this hub or one above it.",
            ));
        }
    }
    found
}

/// Returns the name and the allowance of `hub`'s class.
fn class(tree: &Tree, hub: &Guide) -> (&'static str, Allowance) {
    let budget = &tree.settings.budget;
    let speaks = markdown::read(&hub.text)
        .headings
        .iter()
        .any(|(level, words, _)| *level == 2 && words == "Language");
    match (folder_of(&hub.path).as_str(), speaks) {
        (".", _) => ("the root's hub", budget.root),
        (_, true) => ("a hub with `## Language`", budget.language),
        (_, false) => ("a hub", budget.hub),
    }
}

/// Returns the paths of the hubs from the root down to the one at `path`, itself among them.
fn above(path: &str) -> impl Iterator<Item = String> {
    let folder = folder_of(path);
    let parts: Vec<String> = if folder == "." {
        Vec::new()
    } else {
        folder.split('/').map(str::to_owned).collect()
    };
    (0..=parts.len()).map(move |count| {
        if count == 0 {
            hub_of(".")
        } else {
            hub_of(
                &parts
                    .iter()
                    .take(count)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("/"),
            )
        }
    })
}
