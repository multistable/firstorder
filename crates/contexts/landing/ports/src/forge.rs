// SPDX-License-Identifier: Apache-2.0
//! The forge, as a port: what landing asks of the service that holds the repositories and their pull requests, and how it reads what that service sends by itself.

use landing_domain::Said;
use wire::landing::{EventName, ForgeFailure, PullFound, PullRef};

use crate::Unreadable;

/// The forge, as landing reads it: [`Forge::read`] asks it, and [`Forge::told`] reads what it sent by itself, and asks it nothing.
///
/// An adapter answers each call of [`Forge::read`] with one asking, which puts a question to the forge for each pull of the call, and after a failure (of the forge) puts no question a second time by itself, so that whoever calls it decides when to ask again. Once the forge itself fails a question, as [`Failed::of`](crate::Failed::of) sorts its failure, the asking puts no further question: where it refuses the credentials, says that it is limited, whether or not it says until when, does not answer, or answers in a form that the adapter cannot read, each pull after it in the call is answered as that pull was, limited until the same time, or unreachable where the forge said no time. A pull that the forge does not hold is that pull's own answer, and the asking goes on. This is the one place that says where an asking ends; the clauses of the feature `suite` hold every forge to it. What one question takes is no second one: a redirect that the forge sends, or a credential that the adapter renews before it asks.
pub trait Forge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in the order asked: the pull as found, or the failure (of the forge) that says why it was not found, so that one pull not found leaves the others found.
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send;

    /// Returns what the delivery (of the forge) says whose event is `event` and whose body is `body`, in the forge's own words. It reads what it is handed, and asks the forge nothing: who kept the delivery proved that it is the forge's.
    ///
    /// # Errors
    ///
    /// Why the body did not read, which names nothing of it.
    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable>;
}
