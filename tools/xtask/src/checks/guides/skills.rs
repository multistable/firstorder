// SPDX-License-Identifier: Apache-2.0
//! `GUIDE-004`: the guides that are no hub. A skill's front matter names its folder and says what the skill is for; an index, a reference, a pattern and a card are within their lines; each reference is linked from its index; none holds raw HTML.

use super::{Guide, Kind, Tree, finding, folder_of, markdown};
use crate::finding::Finding;

/// The rule.
const RULE: &str = "GUIDE-004";

/// Returns a finding for each way in which a skill, a reference, a pattern or a card is out of its form.
pub(super) fn check(tree: &Tree) -> Vec<Finding> {
    let budget = &tree.settings.budget;
    let mut found = Vec::new();
    for guide in &tree.guides {
        let (name, most) = match guide.kind {
            Kind::Index => ("a skill's index", budget.index),
            Kind::Reference => ("a reference", budget.reference),
            Kind::Pattern => ("a pattern", budget.pattern),
            Kind::Card => ("a rule card", budget.card),
            Kind::Hub | Kind::Top | Kind::Page => continue,
        };
        let read = markdown::read(&guide.text);
        let has = guide.text.lines().count();
        if has > most {
            found.push(finding(
                RULE,
                &guide.path,
                1,
                &format!("It holds {has} lines, and {name} holds {most}."),
                "Cut it, or part it into references that its index links.",
            ));
        }
        for (html, line) in read
            .html
            .iter()
            .filter(|(html, _)| !html.trim_start().starts_with("<!--"))
        {
            found.push(finding(
                RULE,
                &guide.path,
                *line,
                &format!("It holds raw HTML, `{}`.", html.trim()),
                "Say it in Markdown.",
            ));
        }
        if guide.text.starts_with("---\n") && read.front.is_none() {
            found.push(finding(
                RULE,
                &guide.path,
                1,
                "Its front matter opens with `---` and is never closed.",
                "Close it with `---` on a line of its own.",
            ));
        }
        if guide.kind == Kind::Index {
            found.extend(index(tree, guide, read.front.as_deref(), &read.links));
        }
    }
    found
}

/// Returns a finding for a skill's index whose front matter does not name its folder or say what it is for, and for each reference of the skill that it does not link.
fn index(
    tree: &Tree,
    guide: &Guide,
    front: Option<&[String]>,
    links: &[(String, u32)],
) -> Vec<Finding> {
    let mut found = Vec::new();
    let folder = folder_of(&guide.path);
    let skill = folder.rsplit('/').next().unwrap_or_default();
    let value = |key: &str| {
        front?
            .iter()
            .find_map(|line| line.strip_prefix(&format!("{key}:")))
            .map(|value| value.trim().trim_matches('"').to_owned())
    };
    if value("name").as_deref() != Some(skill) {
        let what =
            format!("Its front matter does not open with `name: {skill}`, the name of its folder.");
        found.push(finding(
            RULE,
            &guide.path,
            1,
            &what,
            "Name the skill as its folder is named, between `---` lines at the head.",
        ));
    }
    if value("description").is_none_or(|description| description.is_empty()) {
        found.push(finding(RULE, &guide.path, 1, "Its front matter has no `description`, which says what the skill is for and when to load it.", "Add one, in one line."));
    }
    let linked: Vec<String> = links
        .iter()
        .map(|(target, _)| {
            format!(
                "{folder}/{}",
                target
                    .split('#')
                    .next()
                    .unwrap_or_default()
                    .trim_start_matches("./")
            )
        })
        .collect();
    let references = tree
        .guides
        .iter()
        .filter(|one| one.kind == Kind::Reference && one.path.starts_with(&format!("{folder}/")));
    for reference in references.filter(|one| !linked.contains(&one.path)) {
        found.push(finding(
            RULE,
            &reference.path,
            1,
            "Its skill's index does not link it, so no agent is sent to it.",
            "Link it from the index, where it says when to open it.",
        ));
    }
    found
}
