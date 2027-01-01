// SPDX-License-Identifier: Apache-2.0
//! How an attempt stands, read from what a cluster shows of its Job and of its pod.
//!
//! A container *began* where its status says when it started. A pod is *over* where its phase says that it failed or succeeded: until then its session may still run, or begin, however long it takes, so no time that passes ends an attempt here. What bounds one that never begins is its Job's deadline, or, where its Job is gone, its pod's own, which counts from when a machine took it: one that no machine took is there until somebody removes it. What the cluster shows and this does not know of is read as an attempt that runs too, since one that is said to have ended is handed back, and its turn may go on with another.

use k8s_openapi::api::batch::v1::Job;
use k8s_openapi::api::core::v1::{ContainerState, Pod, PodStatus};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::Time;
use wire::flow::ReturnedLoss;

use super::Unbegun;
use super::job::TAKEN_BACK;
use super::session::SESSION;
use crate::Standing;

/// Returns how the attempt of `job` stands, where `pods` holds every pod of its pool: by its pod, and by the Job alone once that is gone. A cluster makes one pod for a Job, and in a rare case a second: then the attempt runs while either does.
pub(super) fn of(job: &Job, pods: &[Pod]) -> Standing {
    let read: Vec<_> = pods
        .iter()
        .filter(|pod| is_of(pod, job))
        .map(of_pod)
        .collect();
    [Standing::Runs, Standing::Ended]
        .into_iter()
        .find(|standing| read.contains(standing))
        .or_else(|| read.first().copied())
        .or_else(|| of_job(job))
        .unwrap_or(Standing::Runs)
}

/// Whether `pod` is not over and is of none of `jobs`, as where somebody removed its Job and left it: whatever it runs, it runs still.
pub(super) fn outlives_its_job(pod: &Pod, jobs: &[&Job]) -> bool {
    !pod.status.as_ref().is_some_and(is_over) && !jobs.iter().any(|job| is_of(pod, job))
}

/// Returns what of `job` waits for its session to begin: its pod in `pods` whose session has not, or the Job itself where it has no pod and is not over.
pub(super) fn unbegun_of(job: &Job, pods: &[Pod]) -> Option<Unbegun> {
    let mut own = pods.iter().filter(|pod| is_of(pod, job)).peekable();
    if own.peek().is_none() && of_job(job).is_none() {
        return job.metadata.name.clone().map(Unbegun::Podless);
    }
    own.find_map(|pod| unbegun(pod, Unbegun::Waits))
}

/// Returns `pod` where it is not over and its session has not begun: as one that a machine took, where its status says so, and as `untaken` says where it does not.
pub(super) fn unbegun(pod: &Pod, untaken: impl Fn(String) -> Unbegun) -> Option<Unbegun> {
    let nothing = PodStatus::default();
    let status = pod.status.as_ref().unwrap_or(&nothing);
    let waits = match Session::of(status) {
        Session::NotBegun => !is_over(status),
        Session::Runs | Session::Exited(_) => false,
    };
    let name = pod.metadata.name.clone().filter(|_| waits)?;
    let taken = has_a_node(status) || !matches!(status.phase.as_deref(), None | Some("Pending"));
    Some(if taken {
        Unbegun::Taken(name)
    } else {
        untaken(name)
    })
}

/// Whether `job` made `pod`.
fn is_of(pod: &Pod, job: &Job) -> bool {
    let owners = pod.metadata.owner_references.iter().flatten();
    let uid = job.metadata.uid.as_ref();
    owners.into_iter().any(|owner| Some(&owner.uid) == uid)
}

/// Returns how the attempt of `job` stands by the Job alone, or none where the Job is not over.
fn of_job(job: &Job) -> Option<Standing> {
    let status = job.status.as_ref()?;
    let conditions = status.conditions.as_ref()?;
    let holds = |name: &str| {
        conditions
            .iter()
            .find(|condition| condition.type_ == name && condition.status == "True")
    };
    if holds("Complete").is_some() {
        return Some(Standing::Ended);
    }
    let loss = match holds("Failed")?.reason.as_deref() {
        // The one policy that an attempt's Job has is for a pod that its cluster takes back.
        Some("PodFailurePolicy") => ReturnedLoss::Preempted,
        // It counts each pod of its that failed, one that its own end took among them, and apart
        // from those each that succeeded, as one does whose session ended with 0 in its grace.
        Some("DeadlineExceeded")
            if [status.failed, status.succeeded]
                .iter()
                .all(|pods| pods.unwrap_or_default() == 0) =>
        {
            ReturnedLoss::NeverStarted
        }
        _ => ReturnedLoss::Crashed,
    };
    Some(Standing::Lost(loss))
}

/// Returns how an attempt stands by its pod `pod`.
fn of_pod(pod: &Pod) -> Standing {
    let nothing = PodStatus::default();
    let status = pod.status.as_ref().unwrap_or(&nothing);
    match Session::of(status) {
        // Read first: a session that did its work ended well, whatever then became of its pod.
        Session::Exited(0) => Standing::Ended,
        // One that ended in another way among them: that the cluster took the pod back may be said
        // only once the pod is over.
        _ if !is_over(status) => Standing::Runs,
        _ if is_taken_back(status) => Standing::Lost(ReturnedLoss::Preempted),
        Session::NotBegun => Standing::Lost(ReturnedLoss::NeverStarted),
        Session::Runs | Session::Exited(_) => Standing::Lost(ReturnedLoss::Crashed),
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
            }) if began(ended.started_at.as_ref()) => Self::Exited(ended.exit_code),
            Some(ContainerState {
                running: Some(running),
                ..
            }) if began(running.started_at.as_ref()) => Self::Runs,
            _ => Self::NotBegun,
        }
    }
}

/// Whether a container that is said to have started at `at` began: one that could not start is given the first second of 1970 by some runtimes, which is their word for no time.
fn began(at: Option<&Time>) -> bool {
    at.is_some_and(|at| at.0.as_second() != 0)
}

/// Whether a pod whose status is `status` is over: nothing of it runs any more, or will.
fn is_over(status: &PodStatus) -> bool {
    matches!(status.phase.as_deref(), Some("Failed" | "Succeeded"))
}

/// Whether `status` says that the cluster takes its pod back.
fn is_taken_back(status: &PodStatus) -> bool {
    holds(status, TAKEN_BACK)
}

/// Whether `status` says that a machine took its pod.
fn has_a_node(status: &PodStatus) -> bool {
    holds(status, "PodScheduled")
}

/// Whether the condition `name` of `status` is said to hold.
fn holds(status: &PodStatus, name: &str) -> bool {
    let mut conditions = status.conditions.iter().flatten();
    conditions.any(|condition| condition.type_ == name && condition.status == "True")
}
