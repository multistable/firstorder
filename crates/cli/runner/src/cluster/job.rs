// SPDX-License-Identifier: Apache-2.0
//! The Job of an attempt and the Secret that it owns, as a pool's runner makes them; the one name that both have; and which attempt a Job is of.

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};

use k8s_openapi::ByteString;
use k8s_openapi::api::batch::v1::{
    Job, JobSpec, PodFailurePolicy, PodFailurePolicyOnPodConditionsPattern, PodFailurePolicyRule,
};
use k8s_openapi::api::core::v1::{
    Capabilities, Container, Pod, PodSecurityContext, PodSpec, PodTemplateSpec, SeccompProfile,
    Secret, SecretVolumeSource, SecurityContext, Volume, VolumeMount,
};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::{ObjectMeta, OwnerReference};
use sha2::{Digest as _, Sha256};
use wire::access::OrganisationId;
use wire::board::Seconds;
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber};
use wire::object::Id;

use super::failure::ClusterFailure;

/// What the name of an attempt's Job begins with. What follows is [`HEX`] characters of a digest.
const PREFIX: &str = "fo-";

/// How many characters of the digest a name holds: 128 bits, so that no two attempts share one.
const HEX: usize = 32;

/// The labels of an attempt's Job and of its pod, which say what its name cannot.
const ORGANISATION: &str = "firstorder-organisation";
/// The label that names the pool.
const POOL: &str = "firstorder-pool";
/// The label that names the attempt's card.
const CARD: &str = "firstorder-card";
/// The label that names the attempt's turn.
const TURN: &str = "firstorder-turn";
/// The label that names the attempt within its turn.
const ATTEMPT: &str = "firstorder-attempt";

/// The one container of an attempt's pod.
pub(super) const SESSION: &str = "session";

/// The condition of a pod that its cluster takes back: evicted, drained or preempted, or its node gone.
pub(super) const TAKEN_BACK: &str = "DisruptionTarget";

/// The volume that shows an attempt's Secret, each of whose files stands in [`ORDER_FOLDER`].
const ORDER: &str = "order";

/// The folder in which the session reads its work order and its token.
const ORDER_FOLDER: &str = "/run/order";

/// The user and the group that the session runs as, which are nobody's on a node.
const NOBODY: i64 = 65532;

/// How long a pod that is asked to end may take, in seconds.
const GRACE_SECONDS: i64 = 180;

/// How long a Job is there after it ended, in seconds, where no runner removes it.
const KEPT_SECONDS: i32 = 3600;

/// A pool whose attempts run in a cluster: what names it, and where in the cluster they run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterPool {
    /// The namespace in which each attempt's Job and Secret are made.
    pub namespace: String,
    /// The organisation whose pool it is.
    pub organisation: OrganisationId,
    /// The pool.
    pub pool: Id,
}

/// What an attempt's Job runs. It is what every attempt's session needs, whatever its kind: the account that it runs as, what it may use, where it may run and what else it is given are not here, and a cluster that holds its Jobs to those refuses one that is made from this alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobSession {
    /// The image, by its digest.
    pub image: String,
    /// How long it may run, after which the cluster ends it.
    pub longest: Seconds,
}

/// What a cluster calls one Job, and no other that has or had its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobUid(String);

impl JobUid {
    /// Returns the uid of `job`, which the cluster gives each that it makes.
    pub(super) fn of(job: &Job) -> Result<Self, ClusterFailure> {
        let uid = job.metadata.uid.clone();
        uid.map(Self).ok_or_else(|| ClusterFailure::lacks("uid"))
    }

    /// Returns the uid as the cluster writes it.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// The files of an attempt's Secret, each by its name, as its session reads them: its attempt token is among them, so no line of a log and no failure may hold one.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretFiles(BTreeMap<String, Vec<u8>>);

impl SecretFiles {
    /// Returns the files `files`, each by its name.
    #[must_use]
    pub const fn new(files: BTreeMap<String, Vec<u8>>) -> Self {
        Self(files)
    }
}

/// The files' names alone.
impl Debug for SecretFiles {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.0.keys()).finish()
    }
}

impl ClusterPool {
    /// Returns the name of `attempt`'s Job and of its Secret: `fo-`, and half of the digest of what tells the attempt from every other in the cluster. No id holds the `/` between them. A later release names an attempt so too, since an attempt outlives the release that started it.
    pub(super) fn name(&self, attempt: AttemptRef) -> String {
        let whole = format!(
            "{}/{}/{}/{}/{}",
            self.organisation, self.pool, attempt.card, attempt.turn, attempt.attempt
        );
        let mut digest = hex::encode(Sha256::digest(whole));
        digest.truncate(HEX);
        format!("{PREFIX}{digest}")
    }

    /// Returns the labels of `attempt`'s Job and of its pod, from which the attempt is read again.
    fn labels(&self, attempt: AttemptRef) -> BTreeMap<String, String> {
        [
            (ORGANISATION, self.organisation.to_string()),
            (POOL, self.pool.to_string()),
            (CARD, attempt.card.to_string()),
            (TURN, attempt.turn.to_string()),
            (ATTEMPT, attempt.attempt.to_string()),
        ]
        .map(|(label, value)| (label.to_owned(), value))
        .into()
    }

    /// Returns what a list is asked for by: the labels that the pool's every Job and pod has.
    pub(super) fn selector(&self) -> String {
        format!("{ORGANISATION}={},{POOL}={}", self.organisation, self.pool)
    }

    /// Returns the attempt of this pool that `job` is of: the one that its labels say, where its name is the one that they give. None where it is no attempt's.
    pub(super) fn attempt(&self, job: &Job) -> Option<AttemptRef> {
        let attempt = self.labelled(&job.metadata)?;
        (job.metadata.name == Some(self.name(attempt))).then_some(attempt)
    }

    /// Returns the attempt of this pool that `pod` is of: the one that its labels say, which its Job gave it. None where it is no attempt's.
    pub(super) fn attempt_of_pod(&self, pod: &Pod) -> Option<AttemptRef> {
        self.labelled(&pod.metadata)
    }

    /// Returns the attempt of this pool that the labels of `metadata` say, where they are all that such an attempt's Job and pod have.
    fn labelled(&self, metadata: &ObjectMeta) -> Option<AttemptRef> {
        let labels = metadata.labels.as_ref()?;
        let attempt = AttemptRef {
            card: labels.get(CARD)?.parse().ok()?,
            turn: TurnNumber::new(labels.get(TURN)?.parse().ok()?),
            attempt: AttemptNumber::new(labels.get(ATTEMPT)?.parse().ok()?),
        };
        let its_own = self.labels(attempt);
        its_own
            .iter()
            .all(|(label, value)| labels.get(label) == Some(value))
            .then_some(attempt)
    }

    /// Returns the attempt that `job` is of, as [`attempt`](Self::attempt) does, and none where its name is not of the form of an attempt's.
    ///
    /// # Errors
    ///
    /// Returns that the Job is somebody else's, where it has the form of an attempt's name and its labels do not say that attempt.
    pub(super) fn attempt_named(&self, job: &Job) -> Result<Option<AttemptRef>, ClusterFailure> {
        let name = job.metadata.name.as_deref().unwrap_or_default();
        let of_the_form = name.strip_prefix(PREFIX).is_some_and(|digest| {
            digest.len() == HEX
                && digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        });
        match self.attempt(job) {
            Some(attempt) => Ok(Some(attempt)),
            None if of_the_form => Err(ClusterFailure::Strange(name.to_owned())),
            None => Ok(None),
        }
    }

    /// Returns the Job of `attempt`, whose one pod runs `session` once and is never started again.
    pub(super) fn job(&self, attempt: AttemptRef, session: &JobSession) -> Job {
        let labels = self.labels(attempt);
        let longest = i64::from(session.longest.get().get());
        // Where the cluster takes the pod back, the Job fails and says that this is why: a Job
        // whose pod is gone has no other word of it.
        let taken_back = PodFailurePolicyRule {
            action: "FailJob".to_owned(),
            on_pod_conditions: Some(vec![PodFailurePolicyOnPodConditionsPattern {
                type_: TAKEN_BACK.to_owned(),
                status: "True".to_owned(),
            }]),
            ..PodFailurePolicyRule::default()
        };
        Job {
            metadata: ObjectMeta {
                name: Some(self.name(attempt)),
                namespace: Some(self.namespace.clone()),
                labels: Some(labels.clone()),
                ..ObjectMeta::default()
            },
            spec: Some(JobSpec {
                backoff_limit: Some(0),
                parallelism: Some(1),
                completions: Some(1),
                active_deadline_seconds: Some(longest),
                ttl_seconds_after_finished: Some(KEPT_SECONDS),
                pod_failure_policy: Some(PodFailurePolicy {
                    rules: vec![taken_back],
                }),
                template: PodTemplateSpec {
                    metadata: Some(ObjectMeta {
                        labels: Some(labels),
                        ..ObjectMeta::default()
                    }),
                    spec: Some(pod(self.name(attempt), &session.image, longest)),
                },
                ..JobSpec::default()
            }),
            status: None,
        }
    }

    /// Returns the Secret of `attempt`, which holds `files` and which the Job `owner` owns. It cannot be changed once it is made.
    pub(super) fn secret(
        &self,
        attempt: AttemptRef,
        owner: &JobUid,
        files: &SecretFiles,
    ) -> Secret {
        let files = files.0.iter();
        Secret {
            metadata: ObjectMeta {
                name: Some(self.name(attempt)),
                namespace: Some(self.namespace.clone()),
                owner_references: Some(vec![OwnerReference {
                    api_version: "batch/v1".to_owned(),
                    kind: "Job".to_owned(),
                    name: self.name(attempt),
                    uid: owner.0.clone(),
                    controller: Some(false),
                    block_owner_deletion: Some(true),
                }]),
                ..ObjectMeta::default()
            },
            type_: Some("Opaque".to_owned()),
            immutable: Some(true),
            data: Some(
                files
                    .map(|(name, content)| (name.clone(), ByteString(content.clone())))
                    .collect(),
            ),
            string_data: None,
        }
    }
}

/// Returns the pod of an attempt's Job, which runs `image` for `longest` seconds at most, as nobody, with no right of the cluster's and no way to change what it was given: the files of the Secret `secret`, before which it does not begin.
fn pod(secret: String, image: &str, longest: i64) -> PodSpec {
    PodSpec {
        automount_service_account_token: Some(false),
        enable_service_links: Some(false),
        restart_policy: Some("Never".to_owned()),
        active_deadline_seconds: Some(longest),
        termination_grace_period_seconds: Some(GRACE_SECONDS),
        security_context: Some(PodSecurityContext {
            run_as_non_root: Some(true),
            run_as_user: Some(NOBODY),
            run_as_group: Some(NOBODY),
            seccomp_profile: Some(SeccompProfile {
                type_: "RuntimeDefault".to_owned(),
                localhost_profile: None,
            }),
            ..PodSecurityContext::default()
        }),
        containers: vec![Container {
            name: SESSION.to_owned(),
            image: Some(image.to_owned()),
            security_context: Some(SecurityContext {
                allow_privilege_escalation: Some(false),
                read_only_root_filesystem: Some(true),
                capabilities: Some(Capabilities {
                    drop: Some(vec!["ALL".to_owned()]),
                    add: None,
                }),
                ..SecurityContext::default()
            }),
            volume_mounts: Some(vec![VolumeMount {
                name: ORDER.to_owned(),
                mount_path: ORDER_FOLDER.to_owned(),
                read_only: Some(true),
                ..VolumeMount::default()
            }]),
            ..Container::default()
        }],
        volumes: Some(vec![Volume {
            name: ORDER.to_owned(),
            secret: Some(SecretVolumeSource {
                secret_name: Some(secret),
                ..SecretVolumeSource::default()
            }),
            ..Volume::default()
        }]),
        ..PodSpec::default()
    }
}
