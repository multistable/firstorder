// SPDX-License-Identifier: Apache-2.0
//! The forge, as a port: what landing asks of the service that holds the repositories and their pull requests.

use wire::landing::PullRef;

use crate::{Failure, Found};

/// The forge, as landing reads it. An adapter asks the forge once for each call, and after a failure (of the forge) never asks again by itself, so that whoever calls it decides when to ask again. What one asking takes is no second one: a redirect that the forge sends, or a credential that the adapter renews before it asks.
pub trait Forge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in the order asked: the pull as found, or the failure (of the forge) that left it unread, so that one pull that could not be read leaves the others read.
    fn read(&self, pulls: &[PullRef]) -> impl Future<Output = Vec<Result<Found, Failure>>> + Send;
}
