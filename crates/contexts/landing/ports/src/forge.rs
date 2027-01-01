// SPDX-License-Identifier: Apache-2.0
//! The forge, as a port: what landing asks of the service that holds the repositories and their pull requests, and how it reads what that service sends by itself.

use landing_domain::{OnPull, Said};
use wire::landing::{
    BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, RepositoryName,
};

use crate::Unreadable;

/// The forge, as landing reads it: [`Forge::told`] reads what it sent by itself, and asks it nothing, and each other call asks it.
///
/// An adapter answers each call of [`Forge::read`] with one asking, which puts a question to the forge for each pull of the call, and after a failure (of the forge) puts no question a second time by itself, so that whoever calls it decides when to ask again. Once the forge itself fails a question, as [`Failed::of`](crate::Failed::of) sorts its failure, the asking puts no further question: where it refuses the credentials, says that it is limited, whether or not it says until when, does not answer, or answers in a form that the adapter cannot read, each pull after it in the call is answered as that pull was, limited until the same time, or unreachable where the forge said no time. A pull that the forge does not hold is that pull's own answer, and the asking goes on. This is the one place that says where an asking ends; the clauses of the feature `suite` hold every forge to it. What one question takes is no second one: a redirect that the forge sends, or a credential that the adapter renews before it asks.
///
/// [`Forge::of_branch`], [`Forge::on`] and [`Forge::may_write`] each put one question, and none a second time. An answer that came late, was cut off, is longer than the adapter reads, holds less than was asked, or is of another form is a failure (of the forge), and never an answer that holds nothing.
pub trait Forge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in the order asked: the pull as found, or the failure (of the forge) that says why it was not found, so that one pull not found leaves the others found.
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send;

    /// Returns the pulls that were opened from `branch` of `repository` itself, and from no fork, in whatever state, each as found; none where the forge holds none.
    ///
    /// # Errors
    ///
    /// The failure (of the forge) that says why they were not read: missing where the forge does not hold the repository, or does not show it to the program.
    fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> impl Future<Output = Result<Vec<PullFound>, ForgeFailure>> + Send;

    /// Returns what stands on `pull` now: the runs on its latest commit, whether it conflicts, and its newest words (on a pull).
    ///
    /// # Errors
    ///
    /// The failure (of the forge) that says why it was not read.
    fn on(&self, pull: &PullRef) -> impl Future<Output = Result<OnPull, ForgeFailure>> + Send;

    /// Returns whether the person whose login is `person` may write to `repository`, as the forge says of them now; a person whom the forge does not know there may not.
    ///
    /// # Errors
    ///
    /// The failure (of the forge) that says why it did not say: missing where it does not tell the program.
    fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> impl Future<Output = Result<bool, ForgeFailure>> + Send;

    /// Returns what the delivery (of the forge) says whose event is `event` and whose body is `body`, in the forge's own words. It reads what it is handed, and asks the forge nothing: who kept the delivery proved that it is the forge's.
    ///
    /// # Errors
    ///
    /// Why the body did not read, which names nothing of it.
    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable>;
}
