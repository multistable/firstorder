// SPDX-License-Identifier: Apache-2.0
//! What the runner of a pool asks of a cluster, for the attempts that the pool runs there: six calls, each made once. It makes an attempt's Job, and the Secret that the Job owns; it reads one Job; it lists the pool's Jobs, and their pods; and it removes a Job.
//!
//! `kube` makes the calls, and none of its types leaves this module: what a call comes to, and why it failed, are values of the runner's own. Three things that the library does not do are done here: a call is given up after [`LONGEST_WAIT`], a list is told from a part of one, and an answer of which a part is missing is told from a whole one where it holds what no log line may.

mod failure;
#[cfg(feature = "testing")]
mod in_memory;
mod job;
mod launcher;
mod session;
mod standing;

use std::time::Duration;

use k8s_openapi::NamespaceResourceScope;
use k8s_openapi::api::batch::v1::Job;
use k8s_openapi::api::core::v1::{Pod, Secret};
use k8s_openapi::serde::de::DeserializeOwned;
use kube::api::{Api, DeleteParams, ListParams, PostParams, Preconditions};
use kube::core::Request;
use kube::{Client, Config, Resource};
use serde_json::Value;
use wire::flow::AttemptRef;

use crate::{Held, Standing};

pub use failure::ClusterFailure;
#[cfg(feature = "testing")]
pub use in_memory::Asked;
#[cfg(feature = "testing")]
pub(crate) use in_memory::{Answer, Close};
pub use job::{ClusterPool, JobUid, SecretFiles};
pub use launcher::ClusterLauncher;
pub use session::{JobSession, KindSession, Sessions, Toleration};

/// The longest that one call of a cluster may take, from opening its connection to the last byte of its answer. The library gives a call no longest wait of its own.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// The most Jobs, or pods, that one list asks for. Each Job of a pool has one pod, and a pool runs far fewer attempts at once.
const MOST_LISTED: u32 = 500;

/// What a call came to that makes something for an attempt, under the attempt's one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Making<T> {
    /// It was made, and this is what the cluster says of it.
    Made(T),
    /// Something has that name already, or is being removed and has it still, so the call made nothing. It does not say whose that is: an earlier call may have made it, whose answer was lost, or somebody else may have.
    Taken,
}

/// What stands in a cluster under the name of an attempt's Job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobSeen {
    /// Nothing does. A pod of the attempt may still run all the same, where somebody removed the Job by another way than [`Cluster::remove_job`]'s: [`Cluster::held`] has it.
    NotThere,
    /// The attempt's own Job.
    There(JobUid),
    /// The attempt's own Job, which is being removed: it has the name until its pod is gone.
    Leaving(JobUid),
    /// A Job that is not the attempt's, since its labels do not say so. Somebody else made it.
    Strange,
}

/// What a call came to that removes a Job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    /// The Job is being removed, and its pod before it: it is there until nothing of it runs.
    Underway,
    /// No Job has the name, so nothing was removed. A pod of the attempt may still run, as [`JobSeen::NotThere`] says.
    NotThere,
}

/// What a cluster has of one pool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoolSeen {
    /// Every attempt of the pool, each once.
    pub attempts: Vec<AttemptSeen>,
    /// The name of each Job that has the pool's labels and is no attempt's: one by which the pool tries itself, or one that somebody else made.
    pub passed_over: Vec<String>,
}

/// An attempt that a cluster has, and what of it is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttemptSeen {
    /// The attempt, and how it stands.
    pub held: Held,
    /// Its Job. None where that is gone, and a pod of its is not over: no runner can end that one.
    pub job: Option<JobUid>,
    /// What of it waits for its session to begin, where that has not.
    pub unbegun: Option<Unbegun>,
}

/// What waits for a session that has not begun, by its name: a pod, or a Job that has none.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unbegun {
    /// The Job, which is not over and has no pod: the cluster made it none yet, or cannot.
    Podless(String),
    /// No machine took it yet. Its Job is there, and ends it at its deadline or by its removal.
    Waits(String),
    /// No machine took it yet, and its Job is gone, so that nothing ends it but a person who removes it.
    Left(String),
    /// A machine took it, so that its own deadline ends it, its Job gone or not. Its session waits for what it starts from: its attempt's Secret, its image, or a Secret of its kind.
    Taken(String),
}

/// A cluster, as the runner of one pool asks it. Its calls are made on a runtime of tokio's, on which it was made too.
#[derive(Clone)]
pub struct Cluster {
    /// What carries each call.
    client: Client,
    /// The pool whose attempts it runs.
    pool: ClusterPool,
}

impl Cluster {
    /// Returns the cluster that this process runs in, by the address, the token and the authority that a cluster gives each pod that may ask it. The library reads the token's file and the authority's again as they are renewed.
    ///
    /// # Errors
    ///
    /// Returns why the process has none of these: it runs in no cluster, or its pod is given no token.
    pub fn around(pool: ClusterPool) -> Result<Self, ClusterFailure> {
        let config = Config::incluster_env().map_err(|error| ClusterFailure::outside(&error))?;
        Self::asked_by(config, pool)
    }

    /// Returns the cluster at `address`, which is shown no token, for a test that listens there.
    ///
    /// # Errors
    ///
    /// Returns why `address` is none.
    #[cfg(feature = "testing")]
    pub fn at(address: &str, pool: ClusterPool) -> Result<Self, ClusterFailure> {
        let address = address
            .parse()
            .map_err(|error| ClusterFailure::outside(&error))?;
        Self::asked_by(Config::new(address), pool)
    }

    /// Returns the cluster at `address`, as [`at`](Self::at) does, which is believed by the word of one authority, whose certificate `root` is, as DER.
    ///
    /// # Errors
    ///
    /// Returns why `address` is none.
    #[cfg(feature = "testing")]
    pub fn believing(
        address: &str,
        root: &[u8],
        pool: ClusterPool,
    ) -> Result<Self, ClusterFailure> {
        let address = address
            .parse()
            .map_err(|error| ClusterFailure::outside(&error))?;
        let mut config = Config::new(address);
        config.root_cert = Some(vec![root.to_vec()]);
        Self::asked_by(config, pool)
    }

    /// Returns the cluster that `config` says how to ask, each of whose calls is made once.
    fn asked_by(mut config: Config, pool: ClusterPool) -> Result<Self, ClusterFailure> {
        // The library would send a call again, up to 15 times, where a cluster answers 429, 503 or
        // 504, and one that makes a Job among them: where the first one did make it, the caller
        // would be told that the name is taken.
        config.default_retry = false;
        let client = Client::try_from(config).map_err(|error| ClusterFailure::outside(&error))?;
        Ok(Self { client, pool })
    }

    /// Makes the Job of `attempt`, whose one container is `session`. Its pod waits for the attempt's Secret, so nothing of it runs before [`make_secret`](Self::make_secret) made that.
    ///
    /// # Errors
    ///
    /// Returns why no Job was made, or why it is not known whether one was.
    pub async fn make_job(
        &self,
        attempt: AttemptRef,
        session: &JobSession<'_>,
    ) -> Result<Making<JobUid>, ClusterFailure> {
        let job = self.pool.job(attempt, session);
        let jobs = self.api::<Job>();
        let made = answered(jobs.create(&PostParams::default(), &job)).await;
        match made {
            Ok(job) => JobUid::of(&job).map(Making::Made),
            Err(failure) if failure.is_a_name_taken() => Ok(Making::Taken),
            Err(failure) => Err(failure),
        }
    }

    /// Makes the Secret of `attempt`, which holds `files` and which the Job `owner` owns, so that the cluster removes it with that Job.
    ///
    /// # Errors
    ///
    /// Returns why no Secret was made, or why it is not known whether one was. It holds no word of what the cluster said, which may repeat what it was given.
    pub async fn make_secret(
        &self,
        attempt: AttemptRef,
        owner: &JobUid,
        files: &SecretFiles,
    ) -> Result<Making<()>, ClusterFailure> {
        let secret = self.pool.secret(attempt, owner, files);
        let url = Secret::url_path(&(), Some(&self.pool.namespace));
        // Asked for as text: where an answer does not read as a Secret, the library writes the
        // whole of it to a log line, with the attempt's token. It is read as any JSON is, since
        // what is wrong with that is said by its place, and never by a word of the answer.
        let made = answered(async {
            let secret = serde_json::to_vec(&secret).map_err(kube::Error::SerdeError)?;
            let request = Request::new(url)
                .create(&PostParams::default(), secret)
                .map_err(kube::Error::BuildRequest)?;
            let text = self.client.request_text(request).await?;
            serde_json::from_str::<Value>(&text).map_err(kube::Error::SerdeError)
        })
        .await;
        match made {
            Ok(secret)
                if secret
                    .pointer("/metadata/uid")
                    .is_some_and(Value::is_string) =>
            {
                Ok(Making::Made(()))
            }
            Ok(_) => Err(ClusterFailure::lacks("uid")),
            Err(failure) if failure.is_a_name_taken() => Ok(Making::Taken),
            Err(failure) => Err(failure.untold()),
        }
    }

    /// Returns what stands under the name of `attempt`'s Job.
    ///
    /// # Errors
    ///
    /// Returns why the cluster did not say.
    pub async fn job(&self, attempt: AttemptRef) -> Result<JobSeen, ClusterFailure> {
        let name = self.pool.name(attempt);
        let job = match answered(self.api::<Job>().get(&name)).await {
            Ok(job) => job,
            Err(failure) if failure.is_nothing_there() => return Ok(JobSeen::NotThere),
            Err(failure) => return Err(failure),
        };
        if job.metadata.name.is_none() {
            return Err(ClusterFailure::lacks("name"));
        }
        if self.pool.attempt(&job) != Some(attempt) {
            return Ok(JobSeen::Strange);
        }
        let uid = JobUid::of(&job)?;
        Ok(match job.metadata.deletion_timestamp {
            Some(_) => JobSeen::Leaving(uid),
            None => JobSeen::There(uid),
        })
    }

    /// Returns what the cluster has of the pool: every attempt, and how each stands by what it shows. That is each that has a Job, one that is being removed among them; and each that has no Job any more and a pod that is not over, which runs, since whoever removed the Job left it. A Job with the pool's labels that is no attempt's, by its labels and its name together, is named and left alone, and hides no attempt; a pod whose labels name none is left alone too.
    ///
    /// # Errors
    ///
    /// Returns why they could not all be read: a list did not come, or came in part. Those that could be read are never returned alone.
    pub async fn held(&self) -> Result<PoolSeen, ClusterFailure> {
        // The Jobs first: one that is made after they were listed is held by its pod.
        let jobs = self.listed::<Job>().await?;
        let pods = self.listed::<Pod>().await?;
        let (mut seen, mut own) = (PoolSeen::default(), Vec::new());
        for job in &jobs {
            let Some(attempt) = self.pool.attempt(job) else {
                seen.passed_over.extend(job.metadata.name.clone());
                continue;
            };
            let standing = standing::of(job, &pods);
            own.push(job);
            seen.attempts.push(AttemptSeen {
                held: Held { attempt, standing },
                job: Some(JobUid::of(job)?),
                unbegun: standing::unbegun_of(job, &pods),
            });
        }
        for pod in &pods {
            if !standing::outlives_its_job(pod, &own) {
                continue;
            }
            let Some(attempt) = self.pool.attempt_of_pod(pod) else {
                continue;
            };
            let standing = Standing::Runs;
            let left = standing::unbegun(pod, Unbegun::Left);
            // Its Job may have been made anew, beside a pod of the one before.
            let mut attempts = seen.attempts.iter_mut();
            match attempts.find(|seen| seen.held.attempt == attempt) {
                Some(seen) => {
                    seen.held.standing = standing;
                    seen.unbegun = left.or(seen.unbegun.take());
                }
                None => seen.attempts.push(AttemptSeen {
                    held: Held { attempt, standing },
                    job: None,
                    unbegun: left,
                }),
            }
        }
        Ok(seen)
    }

    /// Removes the Job of `attempt` whose uid is `uid`, and no other that has its name. It removes the Job's pod first, and the Job stays in the cluster until that pod is gone, so that the Job is no longer there only once nothing of it runs.
    ///
    /// # Errors
    ///
    /// Returns why it is not being removed, or why that is not known. A Job that has the name and another uid is left alone, and the cluster refuses the call.
    pub async fn remove_job(
        &self,
        attempt: AttemptRef,
        uid: &JobUid,
    ) -> Result<Removal, ClusterFailure> {
        let name = self.pool.name(attempt);
        let how = DeleteParams::foreground().preconditions(Preconditions {
            uid: Some(uid.as_str().to_owned()),
            resource_version: None,
        });
        match answered(self.api::<Job>().delete(&name, &how)).await {
            Ok(_) => Ok(Removal::Underway),
            Err(failure) if failure.is_nothing_there() => Ok(Removal::NotThere),
            Err(failure) => Err(failure),
        }
    }

    /// Returns every object of one kind that the pool's labels name, or a failure where the cluster listed a part of them.
    async fn listed<K>(&self) -> Result<Vec<K>, ClusterFailure>
    where
        K: Resource<Scope = NamespaceResourceScope, DynamicType = ()>
            + Clone
            + DeserializeOwned
            + std::fmt::Debug,
    {
        let which = ListParams::default()
            .labels(&self.pool.selector())
            .limit(MOST_LISTED);
        let list = answered(self.api::<K>().list(&which)).await?;
        // A list that goes on says where, and one that is whole says nothing.
        if list.metadata.continue_.is_some_and(|next| !next.is_empty()) {
            return Err(ClusterFailure::NotWhole);
        }
        Ok(list.items)
    }

    /// Returns the calls of one kind of object, in the namespace of the pool's attempts.
    fn api<K>(&self) -> Api<K>
    where
        K: Resource<Scope = NamespaceResourceScope, DynamicType = ()>,
    {
        Api::namespaced(self.client.clone(), &self.pool.namespace)
    }
}

/// Returns what `call` comes to once its answer is whole, or why none came within [`LONGEST_WAIT`].
async fn answered<T>(
    call: impl Future<Output = Result<T, kube::Error>>,
) -> Result<T, ClusterFailure> {
    match tokio::time::timeout(LONGEST_WAIT, call).await {
        Ok(answer) => answer.map_err(ClusterFailure::from),
        Err(_) => Err(ClusterFailure::late(LONGEST_WAIT)),
    }
}
