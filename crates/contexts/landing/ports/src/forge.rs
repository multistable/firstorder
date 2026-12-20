// SPDX-License-Identifier: Apache-2.0
//! The forge, as a port: what landing asks of the service that holds the repositories and their pull requests.

use wire::landing::PullRef;

use crate::{Failure, Found};

/// The forge, as landing reads it. An adapter never asks the forge again by itself, so that whoever calls it decides when to ask again.
pub trait Forge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in the order asked: the pull as found, or the failure (of the forge) that left it unread, so that one pull that could not be read leaves the others read.
    fn read(&self, pulls: &[PullRef]) -> impl Future<Output = Vec<Result<Found, Failure>>> + Send;
}
