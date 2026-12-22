// SPDX-License-Identifier: Apache-2.0
//! The state of a pull that its card's log is owed: the state that the forge holds now, where the log's last line of the pull holds another, as law 12 says.

use wire::landing::{PullFound, PullState};

/// Returns the state (of a pull) that the card's log is owed of the pull `found`, given the state that the log's last line of it holds, `last`, where it has one; none where they agree.
///
/// A draft is open. A merge is the last state that the log holds of a pull, so that nothing is owed after it, and the commit that a merge made is not compared. So a state once written is owed no more.
#[must_use]
pub fn owed(last: Option<&PullState>, found: &PullFound) -> Option<PullState> {
    let agrees = match last {
        None => false,
        Some(PullState::Merged { commit: _ }) => true,
        Some(PullState::Open) => match &found.state {
            PullState::Open => true,
            PullState::Merged { commit: _ } | PullState::Closed => false,
        },
        Some(PullState::Closed) => match &found.state {
            PullState::Closed => true,
            PullState::Open | PullState::Merged { commit: _ } => false,
        },
    };
    (!agrees).then(|| found.state.clone())
}
