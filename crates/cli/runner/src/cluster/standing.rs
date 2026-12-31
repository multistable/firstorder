// SPDX-License-Identifier: Apache-2.0
//! How an attempt stands, read from what a cluster shows of its Job and of its pod.
//!
//! A container *began* where its status says when it started. What the cluster shows and this does not know of is read as an attempt that runs, since one that is said to have ended is handed back, and its turn may go on with another.

use k8s_openapi::api::batch::v1::Job;
use k8s_openapi::api::core::v1::{ContainerState, Pod, PodCondition, PodStatus};
use wire::flow::ReturnedLoss;

use super::job::{SESSION, TAKEN_BACK};
use crate::Standing;

/// How long a pod that has a node may take until its container begins, in seconds: an image that cannot be pulled and a Secret that is not there are each waited for by the cluster without end.
const LONGEST_BEGINNING_SECONDS: i64 = 600;

/// Returns how the attempt of `job` stands at `now`, in seconds since 1970, where `pods` holds every pod of its pool. A cluster makes one pod for a Job, and in a rare case a second: then the attempt runs while either does.
pub(super) fn of(job: &Job, pods: &[Pod], now: i64) -> Standing {
    let over = over(job);
    let read: Vec<_> = pods
        .iter()
        .filter(|pod| is_of(pod, job))
        .map(|pod| of_pod(pod, over, now))
        .collect();
    [Standing::Runs, Standing::Ended]
        .into_iter()
        .find(|standing| read.contains(standing))
        .or_else(|| read.first().copied())
        .or(over)
        .unwrap_or(Standing::Runs)
}

/// Whether `job` made `pod`.
fn is_of(pod: &Pod, job: &Job) -> bool {
    let owners = pod.metadata.owner_references.iter().flatten();
    let uid = job.metadata.uid.as_ref();
    owners.into_iter().any(|owner| Some(&owner.uid) == uid)
}

/// Returns how the attempt of `job` stands by the Job alone, as it does once its pod is gone, or none where the Job is not over.
fn over(job: &Job) -> Option<Standing> {
    let conditions = job.status.as_ref()?.conditions.as_ref()?;
    let holds = |name: &str| {
        conditions
            .iter()
            .find(|condition| condition.type_ == name && condition.status == "True")
    };
    if holds("Complete").is_some() {
        return Some(Standing::Ended);
    }
    // The one policy that an attempt's Job has is for a pod that its cluster takes back.
    let loss = match holds("Failed")?.reason.as_deref() {
        Some("PodFailurePolicy") => ReturnedLoss::Preempted,
        _ => ReturnedLoss::Crashed,
    };
    Some(Standing::Lost(loss))
}

/// Returns how an attempt stands at `now` by its pod `pod`, where `job` is how it stands by its Job alone, none while that is not over.
fn of_pod(pod: &Pod, job: Option<Standing>, now: i64) -> Standing {
    let nothing = PodStatus::default();
    let status = pod.status.as_ref().unwrap_or(&nothing);
    let phase = status.phase.as_deref();
    let over = matches!(phase, Some("Failed" | "Succeeded"));
    match Session::of(status) {
        // Read first: a session that did its work ended well, whatever then became of its pod.
        Session::Exited(0) => Standing::Ended,
        Session::NotBegun if over || job.is_some() => Standing::Lost(ReturnedLoss::NeverStarted),
        _ if condition(status, TAKEN_BACK).is_some() => {
            if over {
                Standing::Lost(ReturnedLoss::Preempted)
            } else {
                Standing::Runs
            }
        }
        Session::Exited(_) => Standing::Lost(ReturnedLoss::Crashed),
        Session::Runs if over => Standing::Lost(ReturnedLoss::Crashed),
        Session::Runs => Standing::Runs,
        // Nothing is heard of the pod's node, so what it does is not known.
        Session::NotBegun if phase == Some("Unknown") => Standing::Runs,
        Session::NotBegun => match condition(status, "PodScheduled").and_then(since) {
            Some(got_a_node) if now - got_a_node >= LONGEST_BEGINNING_SECONDS => {
                Standing::Lost(ReturnedLoss::NeverStarted)
            }
            _ => Standing::Runs,
        },
    }
}

/// What a pod's status says of the attempt's one container.
#[derive(Clone, Copy)]
enum Session {
    /// It has not begun: the status says no time at which it did.
    NotBegun,
    /// It began, and has not ended.
    Runs,
    /// It began, and ended with this status, which a signal gives too.
    Exited(i32),
}

impl Session {
    /// Returns what `status` says of it.
    fn of(status: &PodStatus) -> Self {
        let mut containers = status.container_statuses.iter().flatten();
        let state = containers
            .find(|container| container.name == SESSION)
            .and_then(|container| container.state.as_ref());
        match state {
            Some(ContainerState {
                terminated: Some(ended),
                ..
            }) if ended.started_at.is_some() => Self::Exited(ended.exit_code),
            Some(ContainerState {
                running: Some(running),
                ..
            }) if running.started_at.is_some() => Self::Runs,
            _ => Self::NotBegun,
        }
    }
}

/// Returns the condition `name` of a pod where `status` says that it holds.
fn condition<'a>(status: &'a PodStatus, name: &str) -> Option<&'a PodCondition> {
    let mut conditions = status.conditions.iter().flatten();
    conditions.find(|condition| condition.type_ == name && condition.status == "True")
}

/// Returns since when `condition` is as it is, in seconds since 1970, where the cluster says.
fn since(condition: &PodCondition) -> Option<i64> {
    let since = condition.last_transition_time.as_ref()?;
    Some(since.0.as_second())
}
