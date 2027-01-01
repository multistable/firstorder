// SPDX-License-Identifier: Apache-2.0
//! The forge that a test holds open while an effect (an act owed outside) is performed, over the stand-in that every test of landing and above scripts.

use std::sync::Arc;

use landing_application::testing::{Scripted, found};
use landing_domain::{OnPull, Said};
use landing_ports::{Forge, Unreadable};
use tokio::sync::Notify;
use wire::landing::{
    BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, PullState, RepositoryName,
};

use super::scripted;

/// A forge that a test holds open: it tells that it was asked, waits until the test lets it answer, and answers then as it was scripted; it reads a delivery at once, and answers at once what no effect asks it, the pulls of a branch, what stands on a pull and who may write. A clone is the same forge.
#[derive(Clone)]
pub(in crate::engine) struct Held {
    /// What it answers.
    answers: Scripted,
    /// Told once it is asked.
    pub(super) asked: Arc<Notify>,
    /// Told once it may answer.
    pub(super) let_go: Arc<Notify>,
}

impl Held {
    /// Returns the forge that answers as `answers` does, once it is let answer.
    pub(super) fn answering(answers: Scripted) -> Self {
        Self {
            answers,
            asked: Arc::default(),
            let_go: Arc::default(),
        }
    }

    /// Returns the forge that holds pull 1 in `state`, and says so once it is let answer.
    pub(in crate::engine) fn holding(state: PullState) -> Self {
        Self::answering(scripted(vec![(1, Ok(found(1, state)))]))
    }

    /// Waits until the forge is asked, does `meanwhile` while the asking is open, and then lets it answer, whatever `meanwhile` found.
    pub(in crate::engine) async fn while_asked<T>(&self, meanwhile: impl Future<Output = T>) -> T {
        self.asked.notified().await;
        let did = meanwhile.await;
        self.let_go.notify_one();
        did
    }
}

impl Forge for Held {
    async fn read(&self, pulls: &[PullRef]) -> Vec<Result<PullFound, ForgeFailure>> {
        self.asked.notify_one();
        self.let_go.notified().await;
        self.answers.read(pulls).await
    }

    async fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, ForgeFailure> {
        self.answers.of_branch(repository, branch).await
    }

    async fn on(&self, pull: &PullRef) -> Result<OnPull, ForgeFailure> {
        self.answers.on(pull).await
    }

    async fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> Result<bool, ForgeFailure> {
        self.answers.may_write(repository, person).await
    }

    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.answers.told(event, body)
    }
}
