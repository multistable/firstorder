// SPDX-License-Identifier: Apache-2.0
//! Why the forge did not find a pull.

use wire::Time;

/// Why the forge did not find one pull, from a closed set: each case says whether asking again may answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The forge knows no such pull, or knows the program and does not show it the pull, which it may answer alike. Asking again answers the same until the pull or the program's rights change.
    Missing,
    /// The forge refused the program's credentials, so that it does not know who asks. Asking again answers the same until they are mended.
    Refused,
    /// The forge takes no more of the program's questions until `until`. Asking again before then answers the same, and after it may answer.
    Limited {
        /// When the forge takes the program's questions again.
        until: Time,
    },
    /// The forge did not answer in time, or failed as it answered. Asking again later may answer.
    Unreachable,
    /// The forge answered in a form that the program cannot read. Asking again answers the same until the forge or the program changes.
    Unreadable,
}
