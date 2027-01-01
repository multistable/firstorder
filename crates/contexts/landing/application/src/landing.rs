// SPDX-License-Identifier: Apache-2.0
//! Landing, as one value over the forge that the host built it with.

use std::collections::BTreeSet;
use std::pin::Pin;

use landing_domain::{Came, OnPull, Said, Told, came, unsure};
use landing_ports::{Forge, Unreadable};
use wire::board::LinkAdded;
use wire::landing::{
    BranchName, DeliveryArrival, EventName, ForgeFailure, Login, PullFound, PullRef,
    RepositoryName, StatusName,
};

use crate::Heard;
use crate::asking::{Asking, named};

/// What one asking of the forge answers, as [`Forge::read`] gives it.
type Answers = Vec<Result<PullFound, ForgeFailure>>;

/// What one question of the forge answers, boxed, so that no value names the forge's type.
type Answer<'a, T> = Pin<Box<dyn Future<Output = Result<T, ForgeFailure>> + Send + 'a>>;

/// The forge, as [`Landing`] holds it: [`Forge`], its answer boxed, so that the value names no forge's type.
trait HeldForge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in their order.
    fn ask<'a>(
        &'a self,
        pulls: &'a [PullRef],
    ) -> Pin<Box<dyn Future<Output = Answers> + Send + 'a>>;

    /// Returns the pulls that were opened from `branch` of `repository` itself, as [`Forge::of_branch`] does.
    fn listed<'a>(
        &'a self,
        repository: &'a RepositoryName,
        branch: &'a BranchName,
    ) -> Answer<'a, Vec<PullFound>>;

    /// Returns what stands on `pull`, as [`Forge::on`] does.
    fn stands<'a>(&'a self, pull: &'a PullRef) -> Answer<'a, OnPull>;

    /// Returns whether `person` may write to `repository`, as [`Forge::may_write`] does.
    fn writes<'a>(&'a self, repository: &'a RepositoryName, person: &'a Login) -> Answer<'a, bool>;

    /// Returns what the delivery (of the forge) says whose event is `event` and whose body is `body`, as [`Forge::told`] does.
    ///
    /// # Errors
    ///
    /// As [`Forge::told`] fails.
    fn say(&self, event: &EventName, body: &str) -> Result<Said, Unreadable>;
}

impl<F: Forge> HeldForge for F {
    fn ask<'a>(
        &'a self,
        pulls: &'a [PullRef],
    ) -> Pin<Box<dyn Future<Output = Answers> + Send + 'a>> {
        Box::pin(self.read(pulls))
    }

    fn listed<'a>(
        &'a self,
        repository: &'a RepositoryName,
        branch: &'a BranchName,
    ) -> Answer<'a, Vec<PullFound>> {
        Box::pin(self.of_branch(repository, branch))
    }

    fn stands<'a>(&'a self, pull: &'a PullRef) -> Answer<'a, OnPull> {
        Box::pin(self.on(pull))
    }

    fn writes<'a>(&'a self, repository: &'a RepositoryName, person: &'a Login) -> Answer<'a, bool> {
        Box::pin(self.may_write(repository, person))
    }

    fn say(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.told(event, body)
    }
}

/// Landing, as a context above reaches it: its use cases over the forge that the host built it with.
pub struct Landing {
    /// The forge.
    forge: Box<dyn HeldForge>,
}

impl Landing {
    /// Returns landing over `forge`.
    #[must_use]
    pub fn new(forge: impl Forge + 'static) -> Self {
        Self {
            forge: Box::new(forge),
        }
    }

    /// Reads the pulls that `links` name, as law 13 says: those of the kind `pull` whose address is written as a pull is, each pull once, in one asking of the forge, in the order first named. A pull not found is kept as none; the first answer that the forge itself failed ends the asking, as [`Asking::failed`] says.
    pub async fn read<'a>(&self, links: impl IntoIterator<Item = &'a LinkAdded> + Clone) -> Asking {
        let pulls = asked(links.clone());
        let answers = self.ask(&pulls).await;
        Asking::answered(links, pulls.into_iter().zip(answers))
    }

    /// Asks the forge for `pulls`, in one asking, and answers what it holds now of each, in their order, as its port gives it: the pull as found, or the failure (of the forge) that says why it was not found. It is what [`Landing::read`] asks, for a caller that names pulls and not links.
    pub async fn ask(&self, pulls: &[PullRef]) -> Vec<Result<PullFound, ForgeFailure>> {
        self.forge.ask(pulls).await
    }

    /// Asks the forge, in one question, for the pulls that were opened from `branch` of `repository` itself, and from no fork, in whatever state; none where it holds none.
    ///
    /// # Errors
    ///
    /// The failure (of the forge) that says why they were not read, so that a branch whose pulls were not read is never one with none.
    pub async fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, ForgeFailure> {
        self.forge.listed(repository, branch).await
    }

    /// Reads what stands on `pull`, a card's own, and answers what came on it since `told`, as law 32 says, or none where nothing did. `program` is the program's own login, and `required` the named statuses that the pull's repository requires, or none where the policy does not say.
    ///
    /// It asks the forge one question, and one more of each person who gave a word that is new and would wake the card's agent were they a writer, and of nobody else.
    ///
    /// # Errors
    ///
    /// The first failure (of the forge), after which it asks nothing: what stands on the pull, or who may write, was not read, and nothing is said of what came, so that the same is asked again.
    pub async fn came(
        &self,
        pull: &PullRef,
        told: &Told,
        program: &Login,
        required: Option<&[StatusName]>,
    ) -> Result<Option<Came>, ForgeFailure> {
        let on = self.forge.stands(pull).await?;
        let mut writers = BTreeSet::new();
        for person in unsure(&on, told, program) {
            if self.forge.writes(&pull.repository, person).await? {
                writers.insert(person.clone());
            }
        }
        Ok(came(&on, told, &writers, program, required))
    }

    /// Hears `delivery`, a delivery that the forge sent, and says which pull something was done to. It asks the forge nothing, and says nothing of what was done: what the pull is now, the forge alone says.
    #[must_use]
    pub fn hear(&self, delivery: &DeliveryArrival) -> Heard {
        match self.forge.say(&delivery.event, &delivery.body) {
            Ok(said) => said.pull().cloned().map_or(Heard::NoPull, Heard::Pull),
            Err(Unreadable::NoObject | Unreadable::Missing(_) | Unreadable::Misshapen(_)) => {
                Heard::Unreadable
            }
        }
    }
}

/// Returns the pulls that `links` name, as [`Landing::read`] asks them: each once, in the order first named.
fn asked<'a>(links: impl IntoIterator<Item = &'a LinkAdded>) -> Vec<PullRef> {
    let mut pulls: Vec<PullRef> = Vec::new();
    for (_, pull) in named(links) {
        if !pulls.contains(&pull) {
            pulls.push(pull);
        }
    }
    pulls
}
