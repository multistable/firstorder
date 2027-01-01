// SPDX-License-Identifier: Apache-2.0
//! What the clauses ask of an effect of each kind, each once, by a match over every kind: how something comes to owe its act and comes to owe it no more, what the outside answers of it, what the record of an answer writes and where that is read, and what becomes of an act that a try may have done. A kind that is added stops the build here until it says each.

use access_application::ConsentOutcome;
use access_ports::suite::actor;
use flow_application::{EffectKey, EffectKind, Failed};
use landing_application::Unowned;
use landing_application::testing::found;
use wire::access::{ConsentId, InstallationBound};
use wire::flow::{PullClosed, PullOpened};
use wire::landing::{ForgeFailure, PullState};
use wire::log::Event;

use super::super::super::Both;
use super::super::super::forge::{exchanging, theirs};
use super::super::super::organisations::Outside;
use super::super::{link, linked, pull_line, scripted, unlinked};

/// The most consents that a test brings back, whose codes the outside knows.
const CONSENTS: u8 = 30;

/// What the outside answers of an act.
#[derive(Clone, Copy, Debug)]
pub(super) enum Says {
    /// That the act was done, in one way.
    One,
    /// That the act was done, in a way whose record is told from that of [`Says::One`].
    Another,
    /// Nothing: the outside itself fails the act.
    Nothing,
}

/// What stands recorded of an act: nothing, by default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Recorded {
    /// The lines (of the log) that say what the act brought back, in order.
    pub(super) lines: Vec<Event>,
    /// What came of the consent that owes the act, once it has ended; none of an act that a card owes.
    pub(super) ended: Option<ConsentOutcome>,
}

/// What becomes of an act that a try may have done, where nothing settled the try, as the act's kind says.
#[derive(Clone, Copy, Debug)]
pub(super) enum Lost {
    /// The outside is asked for it again: the act may be done twice.
    Repeats,
    /// It is given up, and what owes it ends: the act may not be done twice.
    GivesUp,
}

/// Returns what becomes of an act of `kind` whose try nothing settled.
pub(super) const fn lost(kind: EffectKind) -> Lost {
    match kind {
        EffectKind::ReadPulls => Lost::Repeats,
        EffectKind::BindInstallation => Lost::GivesUp,
    }
}

/// Returns how many times the outside is asked for an act of `kind`, once its first try was lost and the next was due.
pub(super) const fn askings(kind: EffectKind) -> usize {
    match lost(kind) {
        Lost::Repeats => 2,
        Lost::GivesUp => 1,
    }
}

/// Returns the last calls of the unit that settles a try of `kind` whose act was done: it writes a line, and keeps the row of an act that comes round, or removes that of one that is done once.
pub(super) const fn settling(kind: EffectKind) -> &'static [&'static str] {
    match kind {
        EffectKind::ReadPulls => &["append", "keep_effect", "finish"],
        EffectKind::BindInstallation => &["append", "remove_effect", "finish"],
    }
}

/// Returns the outside of the act of `kind`, which answers what `says` says each time that it is asked; but of a consent's code, which is good once, only the first time, where it takes the code.
pub(super) fn outside(kind: EffectKind, says: Says) -> Outside {
    match kind {
        EffectKind::ReadPulls => {
            let answer = match says {
                Says::One => Ok(found(1, PullState::Open)),
                Says::Another => Ok(found(1, PullState::Closed)),
                Says::Nothing => Err(ForgeFailure::Unreachable),
            };
            Outside::from(&scripted(vec![(1, answer)]))
        }
        EffectKind::BindInstallation => {
            let answers = match says {
                Says::One => vec![Ok(theirs())],
                Says::Another => vec![Err(Unowned::NotTheirs)],
                Says::Nothing => vec![Err(Unowned::Failed(Failed::Unreachable)); 8],
            };
            exchanging((1..=CONSENTS).map(|n| (n, answers.clone())))
        }
    }
}

/// Returns the number of the consent `id`, which is its member's and its installation's too.
fn number_of(id: ConsentId) -> u8 {
    u8::try_from(id.as_uuid().as_u128()).unwrap()
}

/// Returns what the record of the answer `says`, to the act known by `key`, writes, once.
pub(super) fn outcome(key: EffectKey, says: Says) -> Recorded {
    let (lines, ended) = match key {
        EffectKey::ReadPulls(_) => {
            let link = link(1);
            let lines = match says {
                Says::One => vec![Event::PullOpened(PullOpened { link })],
                Says::Another => vec![Event::PullClosed(PullClosed { link })],
                Says::Nothing => vec![],
            };
            (lines, None)
        }
        EffectKey::BindInstallation(consent) => {
            let n = number_of(consent);
            let bound = InstallationBound {
                member: actor(n),
                installation: n.to_string(),
            };
            match says {
                Says::One => (
                    vec![Event::InstallationBound(bound)],
                    Some(ConsentOutcome::Bound),
                ),
                Says::Another => (vec![], Some(ConsentOutcome::NotTheirs)),
                Says::Nothing => (vec![], None),
            }
        }
    };
    Recorded { lines, ended }
}

/// Returns what stands recorded of the act known by `key` once a try of it was lost and the next was due, over an outside that says `says`: what the next try brought back, or that the act was given up.
pub(super) fn after_a_loss(key: EffectKey, says: Says) -> Recorded {
    match lost(key.kind()) {
        Lost::Repeats => outcome(key, says),
        Lost::GivesUp => Recorded {
            lines: vec![],
            ended: Some(ConsentOutcome::Lost),
        },
    }
}

impl Both {
    /// Has something owe the act of `kind` from the next beat on, and returns what the effect is known by: a card, made at `seconds` and linked to a pull a second later; or a consent, which a member who may bind an installation brings back then, and which its number names, as it does the member and the installation.
    pub(super) async fn comes_to_owe(&mut self, kind: EffectKind, seconds: u32) -> EffectKey {
        match kind {
            EffectKind::ReadPulls => {
                let [made] = self.created(seconds, 1).await[..] else {
                    panic!("one card")
                };
                self.written(seconds + 1, &[linked(made, 1)]).await;
                EffectKey::ReadPulls(made)
            }
            EffectKind::BindInstallation => {
                let n = u8::try_from(self.next).unwrap();
                self.next += 1;
                self.admits(n).await;
                let consent = self.brings(seconds + 1, n, n.into()).await;
                EffectKey::BindInstallation(consent)
            }
        }
    }

    /// Has the act known by `key` be owed no more, by what a person does at `seconds`: the card's link is removed, or the consent's member loses the right to bind.
    pub(super) async fn owes_no_more(&self, seconds: u32, key: EffectKey) {
        match key {
            EffectKey::ReadPulls(card) => self.written(seconds, &[unlinked(card, 1)]).await,
            EffectKey::BindInstallation(consent) => {
                self.revoked(seconds, number_of(consent)).await;
            }
        }
    }

    /// Returns what stands recorded of the act known by `key`: the lines of the card that say what an act of its kind brought back, or those of the log that say that the consent's installation is bound, and what came of the consent.
    pub(super) async fn outcomes(&self, key: EffectKey) -> Recorded {
        match key {
            EffectKey::ReadPulls(card) => {
                let mut lines = self.events(card).await;
                lines.retain(|event| pull_line(event).is_some());
                Recorded { lines, ended: None }
            }
            EffectKey::BindInstallation(consent) => {
                let installation = number_of(consent).to_string();
                let bound = self.bound_lines().await.into_iter();
                let its = bound.filter(|(_, bound)| bound.installation == installation);
                Recorded {
                    lines: its.map(|(line, _)| line.event).collect(),
                    ended: self.came_of(consent).await.map(|(outcome, _)| outcome),
                }
            }
        }
    }
}
