// SPDX-License-Identifier: Apache-2.0
//! What one reading of a card's pulls found, which its caller keeps until its unit, and what each link's pull owes the card's log.

use std::collections::BTreeMap;

use wire::Open;
use wire::board::{LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{ForgeFailure, PullFound, PullRef, PullState};

/// What one reading of a card's pulls found: the pull that each link names, and each pull as found. Its caller keeps it, and reads nothing of it but what [`Read::owed`] answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The pull that each link names, of the links that name one.
    links: BTreeMap<LinkId, PullRef>,
    /// Each pull as found; a pull not found is not here.
    found: BTreeMap<PullRef, PullFound>,
}

impl Read {
    /// Returns what was read of the pulls that `links` name, from each pull asked with the forge's answer of it.
    pub(crate) fn new(
        links: BTreeMap<LinkId, PullRef>,
        answers: impl IntoIterator<Item = (PullRef, Result<PullFound, ForgeFailure>)>,
    ) -> Self {
        let found = answers
            .into_iter()
            .filter_map(|(pull, answer)| Some((pull, answer.ok()?)))
            .collect();
        Self { links, found }
    }

    /// Returns the state (of a pull) that the card's log is owed of the pull that `link` names, given the state that the log's last line of that pull holds, `last`, where it has one, as law 12 says; none where they agree, where the link names no pull, or where the pull was not found.
    #[must_use]
    pub fn owed(&self, link: &LinkId, last: Option<&PullState>) -> Option<PullState> {
        let found = self.found.get(self.links.get(link)?)?;
        landing_domain::owed(last, found)
    }
}

/// Returns the pull that each of `links` names, in their order, of those of the kind `pull` whose address is written as a pull is, `owner/name#number`.
pub(crate) fn named<'a>(links: impl IntoIterator<Item = &'a LinkAdded>) -> Vec<(LinkId, PullRef)> {
    let pull = LinkKind::pull();
    links
        .into_iter()
        .filter(|link| link.kind == pull)
        .filter_map(|link| {
            let pull = match &link.target {
                Open::Known(Target::Address(address)) => address.parse().ok()?,
                Open::Known(Target::Card(_)) | Open::Unknown(_) => return None,
            };
            Some((link.link, pull))
        })
        .collect()
}
