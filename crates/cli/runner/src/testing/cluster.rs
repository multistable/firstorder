// SPDX-License-Identifier: Apache-2.0
//! The cluster that a test hands a runner: a small model of a cluster's API, which keeps the objects that it is given, and whose controllers the test plays. It stands where the connection to a cluster does, so that what a runner's calls write and read is what they would write to a cluster and read from one. That a real cluster answers so is shown by a trial, and by no test.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};
use wire::flow::AttemptRef;

use crate::cluster::{Answer, Asked, Close, Cluster, ClusterPool};

/// What becomes of one call of a cluster in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClusterPlay {
    /// The cluster acts on it and answers it, as it does a call with no play.
    Answer,
    /// The call reaches the cluster twice, which acts on it each time, and the second answer comes back.
    Repeat,
    /// The call is lost: the cluster does not act on it, and no answer comes.
    LoseTheCall,
    /// The cluster acts on it, and no answer comes.
    LoseTheAnswer,
    /// The cluster acts on it, half of its answer comes, and the connection breaks.
    BreakTheAnswer,
    /// The cluster acts on it, half of its answer comes, and is said to be all of it.
    CutTheAnswer,
    /// The cluster acts on it, half of its answer comes, and nothing more does.
    StopTheAnswer,
    /// The cluster does not act on it, and refuses it with this status, for this reason.
    Refuse(u16, &'static str),
    /// What stands before the cluster answers in its place, with this status and this text.
    Page(u16, &'static str),
}

/// A cluster in memory. Its clones are the same cluster.
#[derive(Clone, Debug, Default)]
pub struct ClusterInMemory {
    /// What it keeps.
    kept: Arc<Mutex<Kept>>,
}

/// What a cluster in memory keeps.
#[derive(Debug, Default)]
struct Kept {
    /// Each object, by the path of its address.
    objects: BTreeMap<String, Value>,
    /// How many objects were made, from which each takes its uid.
    made: u32,
    /// What becomes of the next calls, in order.
    plays: VecDeque<ClusterPlay>,
    /// Every request, in order, one that was lost among them.
    asked: Vec<Asked>,
}

impl ClusterInMemory {
    /// Returns this cluster as the runner of `pool` asks it.
    #[must_use]
    pub fn asked_by(&self, pool: ClusterPool) -> Cluster {
        let cluster = self.clone();
        Cluster::answered_by(pool, move |asked| cluster.answer(asked))
    }

    /// Gives the next calls `plays`, one each, in order. A call after them is acted on and answered.
    pub fn play(&self, plays: Vec<ClusterPlay>) {
        self.kept().plays = plays.into();
    }

    /// Returns every request that it was asked, in order, one that was lost among them.
    #[must_use]
    pub fn asked(&self) -> Vec<Asked> {
        self.kept().asked.clone()
    }

    /// Keeps `object` at `path`, the path of its address, as one that somebody else made or that a controller of the cluster did.
    pub fn put(&self, path: &str, object: Value) {
        self.kept().objects.insert(path.to_owned(), object);
    }

    /// Returns the path of each object that it keeps, in order.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        self.kept().objects.keys().cloned().collect()
    }

    /// Shows the Job of `attempt` with the status `job`, and one pod of its for each status in `pods`, in place of those that were shown before.
    pub fn show(&self, attempt: AttemptRef, job: Value, pods: Vec<Value>) {
        let mut kept = self.kept();
        let Some((path, mut shown)) = kept.job(attempt) else {
            return;
        };
        let owner = shown.pointer("/metadata/uid").cloned();
        let labels = shown.pointer("/spec/template/metadata/labels").cloned();
        if let Some(fields) = shown.as_object_mut() {
            fields.insert("status".to_owned(), job);
        }
        kept.objects.insert(path.clone(), shown);
        let pod = path.replace("/apis/batch/v1/", "/api/v1/");
        let pod = pod.replace("/jobs/", "/pods/");
        kept.objects.retain(|path, _| !path.starts_with(&pod));
        for (which, status) in pods.into_iter().enumerate() {
            let shown = json!({
                "metadata": {
                    "name": format!("{which}"),
                    "labels": labels,
                    "ownerReferences": [{"apiVersion": "batch/v1", "kind": "Job", "name": "", "uid": owner}],
                },
                "status": status,
            });
            kept.objects.insert(format!("{pod}-{which}"), shown);
        }
    }

    /// Lets the Job of `attempt` go, where it is being removed, as a cluster does once the Job's pod is gone, and whatever the Job owns with it.
    pub fn let_go(&self, attempt: AttemptRef) {
        let mut kept = self.kept();
        let Some((path, job)) = kept.job(attempt) else {
            return;
        };
        if job.pointer("/metadata/deletionTimestamp").is_none() {
            return;
        }
        let uid = job.pointer("/metadata/uid");
        kept.objects.remove(&path);
        kept.objects
            .retain(|_, object| object.pointer("/metadata/ownerReferences/0/uid") != uid);
    }

    /// Returns what it keeps, to be read or changed.
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns the answer to `asked`, as the play of that call has it, none where none ever comes.
    fn answer(&self, asked: &Asked) -> Option<Answer> {
        let mut kept = self.kept();
        kept.asked.push(asked.clone());
        let play = kept.plays.pop_front().unwrap_or(ClusterPlay::Answer);
        let close = match play {
            ClusterPlay::LoseTheCall => return None,
            ClusterPlay::LoseTheAnswer => {
                kept.act(asked);
                return None;
            }
            ClusterPlay::Refuse(status, reason) => {
                return Some(whole(refusal(status, reason, "The test says so.")));
            }
            ClusterPlay::Page(status, text) => {
                return Some(Answer {
                    status,
                    text: text.to_owned(),
                    close: Close::Whole,
                });
            }
            ClusterPlay::Answer => return Some(whole(kept.act(asked))),
            ClusterPlay::Repeat => {
                kept.act(asked);
                return Some(whole(kept.act(asked)));
            }
            ClusterPlay::BreakTheAnswer => Close::Broken,
            ClusterPlay::CutTheAnswer => Close::Whole,
            ClusterPlay::StopTheAnswer => Close::Never,
        };
        let Answer { status, text, .. } = whole(kept.act(asked));
        let half = text.chars().count() / 2;
        Some(Answer {
            status,
            text: text.chars().take(half).collect(),
            close,
        })
    }
}

impl Kept {
    /// Returns the Job of `attempt`, by its labels, and the path of its address.
    fn job(&self, attempt: AttemptRef) -> Option<(String, Value)> {
        let labels = [
            ("card", attempt.card.to_string()),
            ("turn", attempt.turn.to_string()),
            ("attempt", attempt.attempt.to_string()),
        ];
        let is_its = |object: &Value| {
            labels.iter().all(|(label, value)| {
                let label = format!("/metadata/labels/firstorder-{label}");
                object.pointer(&label) == Some(&json!(value))
            })
        };
        self.objects
            .iter()
            .find(|(path, object)| path.contains("/jobs/") && is_its(object))
            .map(|(path, job)| (path.clone(), job.clone()))
    }

    /// Acts on `asked`, and returns the status and the body of the answer.
    fn act(&mut self, asked: &Asked) -> (u16, Value) {
        let path = &asked.path;
        match asked.method.as_str() {
            "POST" => self.make(path, asked.body.clone()),
            "DELETE" => self.remove(path, &asked.body),
            "GET" if path.ends_with("/jobs") || path.ends_with("/pods") => {
                (200, self.list(path, &asked.query))
            }
            "GET" => match self.objects.get(path) {
                Some(object) => (200, object.clone()),
                None => not_found(path),
            },
            // A pool's runner has no right to anything else.
            method => refusal(403, "Forbidden", &format!("{method} {path}")),
        }
    }

    /// Makes `object` in the collection at `path`, where its name is free: it is not while an object of that name is being removed.
    fn make(&mut self, path: &str, mut object: Value) -> (u16, Value) {
        let name = object.pointer("/metadata/name").and_then(Value::as_str);
        let path = format!("{path}/{}", name.unwrap_or_default());
        if self.objects.contains_key(&path) {
            return refusal(409, "AlreadyExists", &format!("{path} already exists"));
        }
        self.made += 1;
        set(&mut object, "uid", json!(format!("uid-{}", self.made)));
        self.objects.insert(path, object.clone());
        (201, object)
    }

    /// Removes the object at `path`, as `how` says: in the foreground, it stays until the test lets it go; any other way, it is gone at once, and what it owns is left.
    fn remove(&mut self, path: &str, how: &Value) -> (u16, Value) {
        let Some(object) = self.objects.get_mut(path) else {
            return not_found(path);
        };
        let wanted = how.pointer("/preconditions/uid");
        if wanted.is_some() && wanted != object.pointer("/metadata/uid") {
            return refusal(409, "Conflict", &format!("{path} has another uid"));
        }
        set(object, "deletionTimestamp", json!("2026-12-19T00:00:00Z"));
        let object = object.clone();
        if how.pointer("/propagationPolicy") != Some(&json!("Foreground")) {
            self.objects.remove(path);
        }
        (200, object)
    }

    /// Returns the list of the collection at `path` that `query` asks for: the objects with each label that it names, as many as it asks for, and where the rest begins if there is any.
    fn list(&self, path: &str, query: &str) -> Value {
        let query = query.replace("%3D", "=").replace("%2C", ",");
        let given = |name: &str| {
            let mut parts = query.split('&');
            parts.find_map(|part| part.strip_prefix(name)?.strip_prefix('='))
        };
        let labels: Vec<_> = given("labelSelector")
            .into_iter()
            .flat_map(|labels| labels.split(','))
            .filter_map(|label| label.split_once('='))
            .collect();
        let limit = given("limit").and_then(|limit| limit.parse().ok());
        let mut items: Vec<_> = self
            .objects
            .iter()
            .filter(|(at, _)| at.starts_with(&format!("{path}/")))
            .map(|(_, object)| object)
            .filter(|object| {
                labels.iter().all(|(label, value)| {
                    object.pointer(&format!("/metadata/labels/{label}")) == Some(&json!(value))
                })
            })
            .collect();
        let rest = limit.filter(|limit| *limit < items.len());
        items.truncate(rest.unwrap_or(items.len()));
        json!({
            "metadata": {"resourceVersion": "1", "continue": rest.map(|_| "the rest")},
            "items": items,
        })
    }
}

/// Sets the field `name` of `object`'s metadata to `value`.
fn set(object: &mut Value, name: &str, value: Value) {
    let metadata = object.pointer_mut("/metadata");
    if let Some(fields) = metadata.and_then(Value::as_object_mut) {
        fields.insert(name.to_owned(), value);
    }
}

/// Returns `answer`, its status and its body, as one that comes whole.
fn whole((status, body): (u16, Value)) -> Answer {
    Answer {
        status,
        text: body.to_string(),
        close: Close::Whole,
    }
}

/// Returns the refusal that a cluster gives where nothing is at `path`.
fn not_found(path: &str) -> (u16, Value) {
    refusal(404, "NotFound", &format!("{path} not found"))
}

/// Returns a refusal as a cluster writes it: `status`, its `reason` and its sentence `message`.
fn refusal(status: u16, reason: &str, message: &str) -> (u16, Value) {
    let refusal = json!({
        "apiVersion": "v1",
        "kind": "Status",
        "metadata": {},
        "status": "Failure",
        "code": status,
        "reason": reason,
        "message": message,
    });
    (status, refusal)
}
