// SPDX-License-Identifier: Apache-2.0
//! The failure (of the forge) that ends an asking, and the one place where a failure (of the forge) is sorted into a missing pull, which ends nothing, and the forge's own failure, which ends the asking.

use wire::Time;
use wire::landing::ForgeFailure;

/// The failure (of the forge) that ended an asking: the forge itself failed, as against a pull that is missing, which is that pull's own answer and ends nothing. A question for a forge token, and one that revokes it, fail so too. A closed set: each says whether asking again may answer, as the failure (of the forge) of the same name says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failed {
    /// The forge refused the program's credentials.
    Refused,
    /// The forge takes no more of the program's questions until `until`.
    Limited {
        /// When the forge takes the program's questions again.
        until: Time,
    },
    /// The forge did not answer in time, failed as it answered, or limited the program's questions without saying until when.
    Unreachable,
    /// The forge answered in a form that the program cannot read.
    Unreadable,
}

impl Failed {
    /// Returns the failure that ends an asking where `failure` is the forge's own; none where the pull is missing, which is that pull's own answer, so that the asking goes on.
    #[must_use]
    pub const fn of(failure: &ForgeFailure) -> Option<Self> {
        match failure {
            ForgeFailure::Missing => None,
            ForgeFailure::Refused => Some(Self::Refused),
            ForgeFailure::Limited { until } => Some(Self::Limited { until: *until }),
            ForgeFailure::Unreachable => Some(Self::Unreachable),
            ForgeFailure::Unreadable => Some(Self::Unreadable),
        }
    }
}
