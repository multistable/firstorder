// SPDX-License-Identifier: Apache-2.0
//! What `land` reads in the words of a pull request: the commit that a record of a review names, the sections of its description, and the trailers of its commits.

use super::OURS;
use super::github::Said;

/// The trailers of the commits that the merge's message carries, in our casing.
const CARRIED: [&str; 6] = [
    "Test-Change",
    "Known-Finding",
    "Shape-Change",
    "Co-Authored-By",
    "Signed-off-by",
    "Assisted-by",
];

/// How many characters a commit's full id holds.
const FULL: usize = 40;

/// Returns the commit that `said` names, where it is a record of a review: by an owner or a member, never edited, its first line `Accepted at` and a commit's full id, 40 lowercase hex characters, alone or in a code span. Whether it counts for the head is `land`'s to judge.
pub(super) fn recorded(said: &Said) -> Option<&str> {
    let ours = OURS.contains(&said.author_association.as_str());
    let unedited = said.created_at == said.updated_at;
    let first = said
        .body
        .as_deref()
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or_default();
    let named = first
        .strip_prefix("Accepted at ")
        .and_then(|rest| rest.split_whitespace().next())
        .map(|id| id.trim_matches('`'))?;
    (ours && unedited && full(named)).then_some(named)
}

/// Whether `id` is a commit's full id, 40 lowercase hex characters: only an id is given to git, never a name that git would resolve, such as a short id or `<id>~0`.
pub(crate) fn full(id: &str) -> bool {
    id.len() == FULL
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Returns each section of `template`, by its heading, that `body` leaves empty or does not hold.
pub(super) fn unfilled(template: &str, body: &str) -> Vec<String> {
    let headings = template.lines().filter(|line| line.starts_with("## "));
    let filled = |heading: &str| {
        let Some(at) = body.lines().position(|line| line.trim() == heading) else {
            return false;
        };
        let below = body
            .lines()
            .skip(at + 1)
            .take_while(|line| !line.starts_with("## "));
        below
            .map(str::trim)
            .any(|line| !line.is_empty() && !line.starts_with("<!--"))
    };
    headings
        .filter(|heading| !filled(heading))
        .map(|heading| heading.trim_start_matches("## ").to_owned())
        .collect()
}

/// Returns the trailers that `messages`, the commits' messages, say, each once, in their order: a key is matched in any casing, as GitHub writes `Co-authored-by`, and written in ours.
pub(super) fn carried<'a>(messages: impl Iterator<Item = &'a str>) -> String {
    let mut said: Vec<String> = Vec::new();
    for line in messages.flat_map(str::lines) {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let Some(ours) = CARRIED
            .iter()
            .find(|one| one.eq_ignore_ascii_case(key.trim()))
        else {
            continue;
        };
        let line = format!("{ours}: {}", value.trim());
        if !said.iter().any(|one| one.eq_ignore_ascii_case(&line)) {
            said.push(line);
        }
    }
    said.join("\n")
}
