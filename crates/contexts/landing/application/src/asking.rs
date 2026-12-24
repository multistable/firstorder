// SPDX-License-Identifier: Apache-2.0
//! What one asking of the forge found of a card's pulls, which its caller keeps until its unit: what each link's pull owes the card's log, whether the asking reached it, and the failure (of the forge) that ended the asking, where the forge itself failed.

use std::collections::{BTreeMap, BTreeSet};

use landing_ports::Failed;
use wire::Open;
use wire::board::{LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{ForgeFailure, PullFound, PullRef, PullState};

/// What one asking of the forge found of a card's pulls: the links that it was given, the pull that each names, each pull as found, each pull that it reached, and the failure (of the forge) that ended it, where one did. Its caller keeps it, and reads nothing of it but what [`Asking::owed`], [`Asking::reached`] and [`Asking::failed`] answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asking {
    /// The links that the asking was given, whether or not each names a pull.
    given: BTreeSet<LinkId>,
    /// The pull that each link names, of the links that name one.
    links: BTreeMap<LinkId, PullRef>,
    /// Each pull as found; a pull not found is not here.
    found: BTreeMap<PullRef, PullFound>,
    /// Each pull that the forge answered, found or missing, before any failure of its own.
    answered: BTreeSet<PullRef>,
    /// The failure (of the forge) that ended the asking, where the forge itself failed.
    failed: Option<Failed>,
}

impl Asking {
    /// Returns what an asking for the pulls of `links` found, from each pull asked with the forge's answer of it, in the order asked, as [`Landing::read`](crate::Landing::read) asks them. The forge's port promises that its own failure ends the asking; this reads where it ended, at the first answer that [`Failed::of`] says is the forge's own: the pulls answered before it are kept, and those after it, or not answered, are not reached.
    #[must_use]
    pub(crate) fn answered<'a>(
        links: impl IntoIterator<Item = &'a LinkAdded> + Clone,
        answers: impl IntoIterator<Item = (PullRef, Result<PullFound, ForgeFailure>)>,
    ) -> Self {
        let mut asking = Self {
            given: links.clone().into_iter().map(|link| link.link).collect(),
            links: named(links).into_iter().collect(),
            found: BTreeMap::new(),
            answered: BTreeSet::new(),
            failed: None,
        };
        for (pull, answer) in answers {
            let failed = match answer {
                Ok(found) => {
                    asking.found.insert(pull.clone(), found);
                    None
                }
                Err(failure) => Failed::of(&failure),
            };
            if failed.is_some() {
                asking.failed = failed;
                break;
            }
            asking.answered.insert(pull);
        }
        asking
    }

    /// Returns whether the asking reached all that `link` may owe: the link was among those given, and names no pull, or names one that the forge answered, found or missing, before any failure of its own. A link added since the asking, or whose pull came after the forge failed, was not reached.
    #[must_use]
    pub fn reached(&self, link: &LinkId) -> bool {
        self.given.contains(link)
            && self
                .links
                .get(link)
                .is_none_or(|pull| self.answered.contains(pull))
    }

    /// Returns the failure (of the forge) that ended the asking, where the forge itself failed; none where every pull asked was answered, found or missing.
    #[must_use]
    pub const fn failed(&self) -> Option<Failed> {
        self.failed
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
