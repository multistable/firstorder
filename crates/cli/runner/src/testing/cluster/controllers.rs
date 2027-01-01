// SPDX-License-Identifier: Apache-2.0
//! The controllers of a cluster in memory that plays itself: they give each Job its pod, begin the pod's session once the attempt's Secret is there, and let a Job that is being removed go, a while after it was asked to. What they fail at is what the launchers' suite makes a launcher fail at.

use std::collections::{BTreeMap, BTreeSet};

use k8s_openapi::ByteString;
use serde_json::{Value, json};
use wire::flow::AttemptRef;

use super::{Kept, labelled, refusal};
use crate::cluster::Asked;
use crate::suite::Fault;

/// What the controllers of a cluster know.
#[derive(Debug, Default)]
pub(super) struct Controllers {
    /// What they make the runner's calls fail at.
    pub(super) faults: Vec<Fault>,
    /// The uid of each Job that they gave its pod.
    given: BTreeSet<String>,
    /// Each session that began, in order: the labels of its pod, and the files of its Secret, each by its name.
    pub(super) begun: Vec<(Value, BTreeMap<String, Vec<u8>>)>,
}

impl Controllers {
    /// Whether they fail at `fault`.
    fn fail_at(&self, fault: Fault) -> bool {
        self.faults.contains(&fault)
    }
}

impl Kept {
    /// Returns the answer to `asked` where the controllers make that call fail: the second of the two lists, so that a part of the pool is read; or the Secret of an attempt, which comes after its Job.
    pub(super) fn fault(&self, asked: &Asked) -> Option<(u16, Value)> {
        let controllers = self.controllers.as_ref()?;
        let said = "The test says so.";
        if asked.method == "GET"
            && asked.path.ends_with("/pods")
            && controllers.fail_at(Fault::Reading)
        {
            return Some(refusal(500, "InternalError", said));
        }
        let secret = asked.method == "POST" && asked.path.ends_with("/secrets");
        let is_of = |attempt: AttemptRef| {
            let job = self.job(attempt).map(|(_, job)| job);
            job.is_some_and(|job| {
                job.pointer("/metadata/name") == asked.body.pointer("/metadata/name")
            })
        };
        let refused = secret
            && controllers.faults.iter().any(|fault| match fault {
                Fault::Starting(attempt) => is_of(*attempt),
                Fault::Reading | Fault::Removing(_) => false,
            });
        refused.then(|| refusal(403, "Forbidden", said))
    }

    /// Lets the controllers act once `asked` was acted on: a Job that is being removed goes once its pool's pods were listed after that, so that a removal which does not wait for it is seen.
    pub(super) fn control(&mut self, asked: &Asked) {
        let Some(mut controllers) = self.controllers.take() else {
            return;
        };
        let jobs: Vec<_> = self
            .objects
            .iter()
            .filter(|(path, _)| path.contains("/jobs/"))
            .map(|(path, job)| (path.clone(), job.clone()))
            .collect();
        for (path, job) in jobs {
            if job.pointer("/metadata/deletionTimestamp").is_none() {
                self.give_a_pod(&mut controllers, &path, &job);
                self.begin(&mut controllers, &path, &job);
                continue;
            }
            let stays = controllers.faults.iter().any(|fault| match fault {
                Fault::Removing(attempt) => self
                    .job(*attempt)
                    .is_some_and(|(its_own, _)| its_own == path),
                Fault::Reading | Fault::Starting(_) => false,
            });
            if asked.method == "GET" && asked.path.ends_with("/pods") && !stays {
                self.release(&path);
            }
        }
        self.controllers = Some(controllers);
    }

    /// Gives `job`, at `path`, its one pod, which a machine takes at once, where it was given none.
    fn give_a_pod(&mut self, controllers: &mut Controllers, path: &str, job: &Value) {
        let uid = job.pointer("/metadata/uid").and_then(Value::as_str);
        if !controllers.given.insert(uid.unwrap_or_default().to_owned()) {
            return;
        }
        let taken = json!([{"type": "PodScheduled", "status": "True"}]);
        self.pods(
            path,
            job,
            vec![json!({"phase": "Pending", "conditions": taken})],
        );
    }

    /// Begins the session of the pod of `job`, at `path`, where it waits and its Secret is there, and keeps what it was given.
    fn begin(&mut self, controllers: &mut Controllers, path: &str, job: &Value) {
        let secret = path.replace("/apis/batch/v1/", "/api/v1/");
        let pod = secret.replace("/jobs/", "/pods/") + "-0";
        let secret = self.objects.get(&secret.replace("/jobs/", "/secrets/"));
        let files = secret.and_then(|secret| secret.pointer("/data").cloned());
        let waits = self.objects.get(&pod).is_some_and(|pod| {
            let phase = pod.pointer("/status/phase");
            phase == Some(&json!("Pending"))
        });
        let (Some(files), true) = (files, waits) else {
            return;
        };
        let files: BTreeMap<String, ByteString> = serde_json::from_value(files).unwrap_or_default();
        let files = files.into_iter().map(|(name, file)| (name, file.0));
        let labels = job.pointer("/metadata/labels").cloned();
        controllers
            .begun
            .push((labels.unwrap_or_default(), files.collect()));
        let running = json!({"startedAt": "2026-12-19T11:00:00Z"});
        let session = json!({"name": "session", "state": {"running": running}});
        let status = json!({"phase": "Running", "containerStatuses": [session]});
        self.pods(path, job, vec![status]);
    }

    /// Whether something of `attempt` runs: a pod with its labels.
    pub(super) fn runs(&self, attempt: AttemptRef) -> bool {
        self.objects.iter().any(|(path, pod)| {
            let labels = pod.pointer("/metadata/labels");
            path.contains("/pods/")
                && labels.is_some_and(|labels| labelled(labels, attempt))
                && pod.pointer("/status/phase") == Some(&json!("Running"))
        })
    }
}
