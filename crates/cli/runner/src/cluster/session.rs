// SPDX-License-Identifier: Apache-2.0
//! What a session runs as in a cluster: the pod that is made for one attempt, of the values that the chart of its pool wrote for the pool's sessions. The chart's rule of admission is made of the same values, and refuses a Job that differs from them.

use std::collections::BTreeMap;

use k8s_openapi::api::core::v1::{
    Capabilities, Container, EmptyDirVolumeSource, EnvVar, PodSecurityContext, PodSpec,
    ResourceRequirements, SeccompProfile, SecretVolumeSource, SecurityContext, Toleration, Volume,
    VolumeMount,
};
use k8s_openapi::apimachinery::pkg::api::resource::Quantity;
use wire::Open;
use wire::access::Kind;
use wire::flow::{AttemptRef, PoolSessions, SessionKind, SessionToleration, WorkOrder};

/// The one container of an attempt's pod.
pub(super) const SESSION: &str = "session";

/// The role of the program's own image that runs an attempt: a scripted turn, until there is a program that runs an agent. `turn` owns the word.
const ROLE: &str = "scripted-turn";

/// The volume that shows an attempt's Secret, each of whose files stands in [`ORDER_FOLDER`].
const ORDER: &str = "order";

/// The folder in which the session reads its work order and its token, and where it begins.
const ORDER_FOLDER: &str = "/run/order";

/// The volume that the session may write.
const SCRATCH: &str = "scratch";

/// The folder that the session may write. A cluster makes it open to every user of its pod, so it asks for no group.
const SCRATCH_FOLDER: &str = "/work";

/// The file of the session's own in which it keeps its token, renewed, and where a command that it runs finds it: the files of its Secret cannot be written.
const TOKEN_FILE: &str = "/work/token";

/// The folder that holds a folder for each Secret of the session's kind, by the Secret's name.
const SECRETS_FOLDER: &str = "/run/secrets";

/// The variable that holds the public half of the engine's key, by which a session can check its order again. A scripted turn does not read it.
const ORDER_KEY_VARIABLE: &str = "FIRSTORDER_ORDER_KEY";

/// The variable that names the attempt: its card, its turn and its number, with a `/` between them.
const ATTEMPT_VARIABLE: &str = "FIRSTORDER_ATTEMPT";

/// The longest that a session may run, in seconds, whatever its order gives it: the longest turn, which the chart's rule takes no Job past.
const LONGEST_SECONDS: i64 = 14_400;

/// How long a pod that is asked to end may take, in seconds.
const GRACE_SECONDS: i64 = 180;

/// What each session of a pool is given in its cluster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sessions {
    /// The values of the pool's sessions, as its chart wrote them.
    pub values: PoolSessions,
    /// The program's address, at which a session calls it.
    pub program: String,
    /// The public half of the engine's key, as it is written. It stands in the Job and not in the attempt's Secret, so that whoever could write such a Secret could bring no order of a key of their own.
    pub order_key: String,
}

/// The session of one attempt, before the attempt is named.
#[derive(Clone, Copy, Debug)]
pub struct JobSession<'a> {
    /// What the pool's sessions are given.
    sessions: &'a Sessions,
    /// The session's kind.
    kind: Kind,
    /// How long it may run, in seconds, after which the cluster ends it.
    longest: i64,
}

impl Sessions {
    /// Returns the session that `order` asks for: of its kind, and for its minutes, or for four hours where it gives more. None where this release does not know that kind.
    #[must_use]
    pub fn session(&self, order: &WorkOrder) -> Option<JobSession<'_>> {
        let kind = match order.kind {
            Open::Known(kind) => kind,
            Open::Unknown(_) => return None,
        };
        let seconds = i64::from(order.limits.minutes.get()) * 60;
        Some(JobSession {
            sessions: self,
            kind,
            longest: seconds.min(LONGEST_SECONDS),
        })
    }
}

impl JobSession<'_> {
    /// Returns the kind, as it is published.
    pub(super) fn kind(&self) -> String {
        Open::Known(self.kind).to_string()
    }

    /// Returns how long the session may run, in seconds.
    pub(super) const fn longest(&self) -> i64 {
        self.longest
    }

    /// Returns the annotations of the Job and of its pod, or none where there are none.
    pub(super) fn annotations(&self) -> Option<BTreeMap<String, String>> {
        Some(self.sessions.values.annotations.clone()).filter(|given| !given.is_empty())
    }

    /// Returns what the session's kind is given.
    const fn given(&self) -> &SessionKind {
        match self.kind {
            Kind::Build => &self.sessions.values.kinds.build,
            Kind::Investigate => &self.sessions.values.kinds.investigate,
        }
    }

    /// Returns the image that the session runs, and the words that it is started with: the kind's own image, with none, so that it runs the command that it was built with; or, where the kind has none, the program's, as its one role that runs an attempt.
    fn runs(&self) -> (&String, Option<Vec<String>>) {
        let own = self.given().image.as_ref();
        own.map_or_else(
            || (&self.sessions.values.image, Some(vec![ROLE.to_owned()])),
            |own| (own, None),
        )
    }

    /// Returns the pod that runs the session of `attempt` once, with no right of the cluster's and no way to change what it was given: the files of the Secret `secret`, before which it does not begin, and those of its kind's Secrets.
    pub(super) fn pod(&self, attempt: AttemptRef, secret: String) -> PodSpec {
        let (values, given) = (&self.sessions.values, self.given());
        let tolerations = values.tolerations.iter().map(tolerated).collect();
        PodSpec {
            service_account_name: Some(given.account.clone()),
            automount_service_account_token: Some(false),
            enable_service_links: Some(false),
            restart_policy: Some("Never".to_owned()),
            active_deadline_seconds: Some(self.longest),
            termination_grace_period_seconds: Some(GRACE_SECONDS),
            runtime_class_name: values.runtime_class.clone(),
            node_selector: Some(values.node_selector.clone()).filter(|labels| !labels.is_empty()),
            tolerations: Some(tolerations).filter(|taints: &Vec<_>| !taints.is_empty()),
            // No number: the image's own holds, and the cluster refuses root.
            security_context: Some(PodSecurityContext {
                run_as_non_root: Some(true),
                seccomp_profile: Some(SeccompProfile {
                    type_: "RuntimeDefault".to_owned(),
                    localhost_profile: None,
                }),
                ..PodSecurityContext::default()
            }),
            containers: vec![self.container(attempt)],
            volumes: Some(self.volumes(secret)),
            ..PodSpec::default()
        }
    }

    /// Returns the one container of `attempt`'s pod. It gives limits alone, since what is not asked for apart is its limit.
    fn container(&self, attempt: AttemptRef) -> Container {
        let given = self.given();
        let (image, words) = self.runs();
        let named = format!("{}/{}/{}", attempt.card, attempt.turn, attempt.attempt);
        let variables = [
            (client::URL_VARIABLE, self.sessions.program.clone()),
            (ORDER_KEY_VARIABLE, self.sessions.order_key.clone()),
            (ATTEMPT_VARIABLE, named),
            (client::TOKEN_FILE_VARIABLE, TOKEN_FILE.to_owned()),
        ];
        let limits = [
            ("cpu", &given.cpu),
            ("memory", &given.memory),
            ("ephemeral-storage", &given.scratch),
        ];
        let read_only = |name: String, folder: String| VolumeMount {
            name,
            mount_path: folder,
            read_only: Some(true),
            ..VolumeMount::default()
        };
        let mut mounts = vec![
            read_only(ORDER.to_owned(), ORDER_FOLDER.to_owned()),
            VolumeMount {
                name: SCRATCH.to_owned(),
                mount_path: SCRATCH_FOLDER.to_owned(),
                ..VolumeMount::default()
            },
        ];
        mounts.extend(
            self.secrets()
                .map(|(volume, secret)| read_only(volume, format!("{SECRETS_FOLDER}/{secret}"))),
        );
        Container {
            name: SESSION.to_owned(),
            image: Some(image.clone()),
            args: words,
            working_dir: Some(ORDER_FOLDER.to_owned()),
            env: Some(
                variables
                    .map(|(name, value)| EnvVar {
                        name: name.to_owned(),
                        value: Some(value),
                        value_from: None,
                    })
                    .into(),
            ),
            resources: Some(ResourceRequirements {
                limits: Some(
                    limits
                        .map(|(name, most)| (name.to_owned(), Quantity(most.clone())))
                        .into(),
                ),
                ..ResourceRequirements::default()
            }),
            security_context: Some(SecurityContext {
                allow_privilege_escalation: Some(false),
                read_only_root_filesystem: Some(!given.writable_root),
                capabilities: Some(Capabilities {
                    drop: Some(vec!["ALL".to_owned()]),
                    add: None,
                }),
                ..SecurityContext::default()
            }),
            volume_mounts: Some(mounts),
            ..Container::default()
        }
    }

    /// Returns the volumes of the pod: the attempt's own Secret `secret`, the folder that the session may write, and each Secret of its kind.
    fn volumes(&self, secret: String) -> Vec<Volume> {
        let of_a_secret = |name: String, secret: String| Volume {
            name,
            secret: Some(SecretVolumeSource {
                secret_name: Some(secret),
                ..SecretVolumeSource::default()
            }),
            ..Volume::default()
        };
        let scratch = Volume {
            name: SCRATCH.to_owned(),
            empty_dir: Some(EmptyDirVolumeSource {
                size_limit: Some(Quantity(self.given().scratch.clone())),
                medium: None,
            }),
            ..Volume::default()
        };
        let mut volumes = vec![of_a_secret(ORDER.to_owned(), secret), scratch];
        volumes.extend(
            self.secrets()
                .map(|(volume, secret)| of_a_secret(volume, secret.clone())),
        );
        volumes
    }

    /// Returns each Secret of the session's kind, by the name of its volume: one of a number, since a Secret's name may be longer than a volume's.
    fn secrets(&self) -> impl Iterator<Item = (String, &String)> {
        let secrets = self.given().secrets.iter();
        secrets
            .enumerate()
            .map(|(which, secret)| (format!("kind-{which}"), secret))
    }
}

/// Returns `taint` as a pod says that it tolerates it.
fn tolerated(taint: &SessionToleration) -> Toleration {
    Toleration {
        key: Some(taint.key.clone()),
        operator: taint.operator.clone(),
        value: taint.value.clone(),
        effect: taint.effect.clone(),
        toleration_seconds: None,
    }
}
