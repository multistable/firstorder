// SPDX-License-Identifier: Apache-2.0
//! The one stand-in for the forge, which the tests of landing and of the parts above it build [`Landing`](crate::Landing) over, and the pulls that they script it with. It keeps the forge's port, as its suite holds every forge to.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use landing_ports::{Failed, Forge};
use wire::landing::{Account, ForgeFailure, PullFound, PullRef, PullState};

/// The pull `multistable/firstorder#n`, which the suite asks too.
pub use landing_ports::suite::pull;

/// A stand-in forge, scripted by its test: it answers each pull as scripted, missing where it is not, and keeps each asking, in order; once it answers a pull with a failure of its own, it answers each pull after it in the call as that pull was, as the port says. A clone keeps the same askings.
#[derive(Clone, Debug, Default)]
pub struct Scripted {
    /// What it answers of each pull.
    answers: BTreeMap<PullRef, Result<PullFound, ForgeFailure>>,
    /// The pulls of each asking, in order.
    asked: Arc<Mutex<Vec<Vec<PullRef>>>>,
}

impl Scripted {
    /// Returns the forge scripted with `answers`, each the answer of its pull.
    #[must_use]
    pub fn new(
        answers: impl IntoIterator<Item = (PullRef, Result<PullFound, ForgeFailure>)>,
    ) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            asked: Arc::default(),
        }
    }

    /// Scripts the forge to answer `pull` with `answer`, in place of what it answered.
    pub fn script(&mut self, pull: PullRef, answer: Result<PullFound, ForgeFailure>) {
        self.answers.insert(pull, answer);
    }

    /// Returns the pulls of each asking, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<Vec<PullRef>> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Forge for Scripted {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(pulls.to_vec());
        let mut failed: Option<ForgeFailure> = None;
        let answers = pulls
            .iter()
            .map(|pull| {
                if let Some(failure) = &failed {
                    return Err(failure.clone());
                }
                let answer = self
                    .answers
                    .get(pull)
                    .cloned()
                    .unwrap_or(Err(ForgeFailure::Missing));
                if let Err(failure) = &answer
                    && Failed::of(failure).is_some()
                {
                    failed = Some(failure.clone());
                }
                answer
            })
            .collect();
        std::future::ready(answers)
    }
}

/// Returns the pull numbered `n` as found in `state`: not a draft, from no fork, a person's, whose text names one card.
///
/// # Panics
///
/// Never: each of its names reads.
#[must_use]
#[expect(
    clippy::panic,
    reason = "a stand-in for tests, whose names are written to read"
)]
pub fn found(n: u32, state: PullState) -> PullFound {
    let (Ok(latest), Ok(branch), Ok(login)) = (
        "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse(),
        "reminder".parse(),
        "ada".parse(),
    ) else {
        panic!("A name of the found pull does not read.");
    };
    PullFound {
        pull: pull(n),
        state,
        draft: false,
        latest,
        branch,
        fork: false,
        author: Account::Person(login),
        text: "Card: FO-12".to_owned(),
    }
}
