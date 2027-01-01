// SPDX-License-Identifier: Apache-2.0
//! GitHub's states of a check run, of a commit's status and of a deployment, each read into landing's state (of a status), whether a delivery says it or an answer.
//!
//! The three sets share words and give none of them two senses, so one function reads them all.

use wire::Open;
use wire::landing::StatusState;

/// Returns the state that GitHub writes as `word`, in small letters; one that the program does not know is kept as it came, a check run's `stale` and a deployment's `inactive` among them.
pub(crate) fn state(word: &str) -> Open<StatusState> {
    let known = match word {
        "queued" | "in_progress" | "waiting" | "requested" | "pending" => StatusState::Pending,
        "success" | "neutral" => StatusState::Passed,
        "skipped" => StatusState::Skipped,
        "cancelled" => StatusState::Cancelled,
        "failure" | "error" | "timed_out" | "action_required" => StatusState::Failed,
        _ => return Open::Unknown(word.into()),
    };
    Open::Known(known)
}
