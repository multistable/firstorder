// SPDX-License-Identifier: Apache-2.0
//! `permission list`: the permissions that the program publishes, each with what is said of it. The list is the program's own, so no server is asked, and nothing is said of what the caller holds.

use wire::access::{Permission, PublishedPermission};
use wire::{Effect, Envelope, Level, Page};

use crate::answers::{Answer, misread};
use crate::commands::Command;
use crate::words::{Form, Given, LIMIT, Places, limit_of};

/// The permissions that the program publishes. Who owns what the program does for a whole organisation reads them, to say what a role may do, so its level is the policy's.
pub(crate) const PERMISSION_LIST: Command = Command {
    words: "permission list",
    says: "List the permissions that the program publishes, in the published order, as many as `--limit` says, and at most 100 where it is left out: each with whether only a person's own act may do it, whether it changes the organisation's configuration and whether a relation to a card may give it; it does not say which of them you hold.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["permission list", "permission list --limit 10"],
    given: "and at most `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[LIMIT],
        either: None,
    },
    run: |_, given, _, _| Answer::of(&answer(given)),
};

/// Answers `permission list` with what its form read of the words after its own: a page of the published permissions, in the order of the program's list, as many as `--limit` says; and, where it was cut, the line that lists them all, which one page holds.
fn answer(given: &Given<'_>) -> Envelope<Page<PublishedPermission>> {
    let limit = match limit_of(given) {
        Ok(limit) => limit,
        Err(unread) => return misread(&PERMISSION_LIST, &unread),
    };
    let published = Permission::ALL.iter().copied().map(Into::into).collect();
    let page = Page::of(published, limit, |total| {
        format!("`--limit {total}` lists all {total}.")
    });
    let all = page.total().to_string();
    let next = page
        .truncated()
        .then(|| PERMISSION_LIST.again(&given.clone().with(LIMIT.name, &all)));
    Envelope::answered(&PERMISSION_LIST.line(), page, next.into_iter().collect())
        .with_args(PERMISSION_LIST.args(given))
}
