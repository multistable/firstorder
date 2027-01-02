// SPDX-License-Identifier: Apache-2.0
//! The launcher over a cluster: each attempt is a Job in the namespace of the pool's sessions, with a Secret that holds what the attempt starts from.
//!
//! **No attempt has two Jobs,** since both would have its one name: where the answer to a making never came, the same making is asked again, and a name that is taken is the answer to the first. **The Job is made before its Secret,** which names the Job as its owner, and nothing of the attempt runs before its Secret is there. So a runner that dies between the two leaves no token that nobody can find, but a Job whose session never begins. The next list names that attempt as one that runs, since no time that passes ends one, and so its claim is not handed out again: it holds its card until its Job's deadline, or until its turn is stopped, and a person is told of it.
//!
//! What a start came to may stay unknown, where a cluster answers nothing. Then the start says that it started, and the next list tells: an attempt that it does not hold is claimed again as the same one, while one that is handed back as never started counts against its turn, and could still begin.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use futures_util::future::join_all;
use tokio::runtime::{Builder, Runtime};
use tokio::time::{Instant, sleep, timeout};
use wire::flow::{AttemptRef, HandedClaim, HandedOrder, WorkOrder};

use super::{
    Cluster, ClusterFailure, ClusterPool, JobSeen, JobSession, JobUid, Making, PoolSeen,
    SecretFiles, Sessions, Unbegun,
};
use crate::{Held, Launcher, LauncherFailure, Removed, Unremoved};

/// The file of an attempt's Secret that holds its work order, in the very text that the engine signed. A turn reads this one, [`TOKEN`] and [`CLAIMED`] by these names on a machine too.
const ORDER: &str = "order";
/// The file of the id of the key that signed that text.
const KEY: &str = "order.key";
/// The file of the signature.
const SIGNATURE: &str = "order.signature";
/// The file of the attempt token.
const TOKEN: &str = "token";
/// The file of when the claim was handed out, which is not there where the claim does not say it.
const CLAIMED: &str = "claimed";

/// How long a removal waits for what it ends to be gone, and how long those that are asked for together do, once for all of them. A session has longer than this to end well, and its removal is asked again in the next round.
const GONE: Duration = Duration::from_secs(5);

/// How often a removal asks meanwhile.
const AGAIN: Duration = Duration::from_secs(1);

/// How long a Job may wait for its pod before a person is told, how long the pod may then wait for a machine, and how long its session may then take to begin.
const TOLD_AFTER: Duration = Duration::from_secs(600);

/// The launcher over a cluster. It asks the cluster on a runtime of its own, and each thing that it is asked returns once the cluster has answered.
pub struct ClusterLauncher {
    /// What carries the calls of the cluster, and keeps their time.
    runtime: Runtime,
    /// The cluster.
    cluster: Cluster,
    /// What each attempt's session is given.
    sessions: Sessions,
    /// What a person was told. Nothing is decided by it.
    told: RefCell<Told>,
}

/// What a person was told of the pool, for as long as it is so.
#[derive(Debug, Default)]
struct Told {
    /// Each pod whose session has not begun, and each Job that has no pod: since when it is seen as it is, and whether a person was told.
    unbegun: BTreeMap<Unbegun, (Instant, bool)>,
    /// Each Job that is no attempt's, by its name.
    passed_over: BTreeSet<String>,
}

/// The Job of an attempt that is started.
#[derive(Debug)]
enum Made {
    /// This start made it, so nothing of the attempt ran before.
    Now(JobUid),
    /// It was there, by an earlier start or by a making of this one whose answer never came.
    Before(JobUid),
}

impl ClusterLauncher {
    /// Returns the launcher of `pool` in the cluster that this process runs in, whose attempts are each given what `sessions` says.
    ///
    /// # Errors
    ///
    /// Returns why this process has no cluster to ask, or no thread to ask it on.
    pub fn around(pool: ClusterPool, sessions: Sessions) -> Result<Self, LauncherFailure> {
        // A thread of its own, so that a connection that the cluster closes between two rounds is
        // seen to close, and is not taken for the next call.
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|error| {
                LauncherFailure::new(format!(
                    "The thread that asks the cluster did not start: {error}."
                ))
            })?;
        let cluster = {
            let _within = runtime.enter();
            Cluster::around(pool)
        };
        let cluster = cluster.map_err(|failure| failed(&failure))?;
        Ok(Self::over(runtime, cluster, sessions))
    }

    /// Returns the launcher over `cluster`, which was made on `runtime`.
    #[must_use]
    pub fn over(runtime: Runtime, cluster: Cluster, sessions: Sessions) -> Self {
        Self {
            runtime,
            cluster,
            sessions,
            told: RefCell::default(),
        }
    }

    /// Lists the pool once, for a runner that has yet to register: whoever registers is its pool's active runner from then on, so one that its cluster lets list nothing, or that does not believe it, is to end before it does, and to take nobody's place.
    ///
    /// # Errors
    ///
    /// Returns why the cluster did not say what it has of the pool, once its log line is written.
    pub fn list(&self) -> Result<(), ClusterFailure> {
        let seen = self.runtime.block_on(self.cluster.held());
        tell_failed("list", &seen);
        seen.map(drop)
    }

    /// Returns what the cluster has of the pool.
    async fn seen(&self) -> Result<PoolSeen, LauncherFailure> {
        let seen = self.cluster.held().await;
        tell_failed("list", &seen);
        seen.map_err(|failure| failed(&failure))
    }

    /// Makes the Job of `attempt`, for `session`, and then its Secret, which holds `files`.
    async fn make(
        &self,
        attempt: AttemptRef,
        session: &JobSession<'_>,
        files: &SecretFiles,
    ) -> Result<(), LauncherFailure> {
        let Some(job) = self.make_job(attempt, session).await? else {
            return Ok(());
        };
        let (Made::Now(uid) | Made::Before(uid)) = &job;
        let ask = async || {
            let made = self.cluster.make_secret(attempt, uid, files).await;
            tell_failed("make_secret", &made);
            made
        };
        let first = ask().await;
        let unheard = first.as_ref().is_err_and(ClusterFailure::is_unknown);
        let made = if unheard { ask().await } else { first };
        let why = match (&job, made) {
            // A Job that was there has its Secret, or may have: the attempt may run already, so the
            // Job is left whatever came of this.
            (_, Ok(Making::Made(()))) | (Made::Before(_), _) => return Ok(()),
            // An earlier making of it, whose answer is this one.
            (Made::Now(_), Ok(Making::Taken)) if unheard => return Ok(()),
            (Made::Now(_), Err(failure)) if failure.is_unknown() => return Ok(()),
            (Made::Now(_), Err(failure)) => failed(&failure),
            // One that stood there before the Job did: an older one, or somebody else's.
            (Made::Now(_), Ok(Making::Taken)) => LauncherFailure::new(
                "A Secret has the attempt's name, and it was not made for the attempt's Job."
                    .to_owned(),
            ),
        };
        let removed = self.end(&[(attempt, uid)], Removed::default()).await;
        if removed.gone.is_empty() {
            // It is there still, so the attempt is held: the next list tells.
            return Ok(());
        }
        Err(why)
    }

    /// Makes the Job of `attempt`, for `session`, or finds the one that is there. None where the attempt is to be left as it is: its Job is being removed, or nobody can tell whether there is one.
    async fn make_job(
        &self,
        attempt: AttemptRef,
        session: &JobSession<'_>,
    ) -> Result<Option<Made>, LauncherFailure> {
        let ask = async || {
            let made = self.cluster.make_job(attempt, session).await;
            tell_failed("make_job", &made);
            made
        };
        let first = ask().await;
        let unheard = first.as_ref().is_err_and(ClusterFailure::is_unknown);
        let made = if unheard { ask().await } else { first };
        let refusal = match made {
            Ok(Making::Made(uid)) => return Ok(Some(Made::Now(uid))),
            Ok(Making::Taken) => None,
            Err(failure) if failure.is_unknown() => None,
            Err(failure) if unheard => Some(failed(&failure)),
            Err(failure) => return Err(failed(&failure)),
        };
        let seen = self.cluster.job(attempt).await;
        tell_failed("read_job", &seen);
        match seen {
            Ok(JobSeen::There(uid)) => Ok(Some(Made::Before(uid))),
            Ok(JobSeen::Strange) => Err(LauncherFailure::new(
                "A Job has the attempt's name, and it is not the attempt's: somebody else made it."
                    .to_owned(),
            )),
            // A making that is heard of later leaves a Job with no Secret, which never begins.
            Ok(JobSeen::NotThere) => refusal.map_or(Ok(None), Err),
            Ok(JobSeen::Leaving(_)) | Err(_) => Ok(None),
        }
    }

    /// Removes each of `attempts`, as [`end`](Self::end) does, by one list of what the cluster has of them.
    async fn end_all(&self, attempts: &[AttemptRef]) -> Removed {
        let seen = match self.seen().await {
            Ok(seen) => seen,
            Err(why) => {
                let held = attempts.iter().map(|attempt| Unremoved {
                    attempt: *attempt,
                    why: why.clone(),
                });
                return Removed {
                    gone: Vec::new(),
                    unremoved: held.collect(),
                };
            }
        };
        let (mut removed, mut ending) = (Removed::default(), Vec::new());
        for attempt in attempts.iter().copied() {
            let mut all = seen.attempts.iter();
            let found = all.find(|one| one.held.attempt == attempt);
            match found.map(|one| &one.job) {
                None => removed.gone.push(attempt),
                Some(Some(uid)) => ending.push((attempt, uid)),
                Some(None) => removed.unremoved.push(Unremoved {
                    attempt,
                    why: LauncherFailure::new(
                        "The attempt's Job is gone, and a pod of it is not over. No runner can end it: it ends at its own deadline, or once a person removes the pod."
                            .to_owned(),
                    ),
                }),
            }
        }
        self.end(&ending, removed).await
    }

    /// Removes the Job of each attempt of `ending`, by its uid, and returns `removed` with what became of each. All are asked for at once and waited for together, until the cluster has nothing of any, no pod of a Job before among it, or until [`GONE`] is over. One is gone where a whole list had nothing of it, and every other failed.
    async fn end(&self, ending: &[(AttemptRef, &JobUid)], mut removed: Removed) -> Removed {
        let calls = ending
            .iter()
            .map(|(attempt, uid)| self.cluster.remove_job(*attempt, uid));
        let mut waits = Vec::new();
        for ((attempt, _), asked) in ending.iter().zip(join_all(calls).await) {
            tell_failed("remove_job", &asked);
            match asked {
                Err(failure) if !failure.is_unknown() => removed.unremoved.push(Unremoved {
                    attempt: *attempt,
                    why: failed(&failure),
                }),
                // One whose answer never came may be underway.
                Ok(_) | Err(_) => waits.push(*attempt),
            }
        }
        let gone = async {
            while !waits.is_empty() {
                // A list that failed says nothing of any.
                if let Ok(seen) = self.seen().await {
                    removed
                        .gone
                        .extend(waits.extract_if(.., |one| !has(&seen, *one)));
                }
                if !waits.is_empty() {
                    sleep(AGAIN).await;
                }
            }
        };
        // What is left says whether the time ran out.
        let _ = timeout(GONE, gone).await;
        let left = waits.into_iter().map(|attempt| Unremoved {
            attempt,
            why: LauncherFailure::new(
                "The attempt is asked to end, and something of it is there still.".to_owned(),
            ),
        });
        removed.unremoved.extend(left);
        removed
    }

    /// Writes one log line at `warn` for what a person is to know of `seen`, once for as long as it is so: each Job that is no attempt's, each Job of an attempt that has had no pod for [`TOLD_AFTER`], and each pod that no machine took in as long, or whose session has not begun in as long since one did.
    fn tell(&self, seen: &PoolSeen) {
        let now = {
            let _within = self.runtime.enter();
            Instant::now()
        };
        let mut told = self.told.borrow_mut();
        let passed_over: BTreeSet<_> = seen.passed_over.iter().cloned().collect();
        for job in passed_over.difference(&told.passed_over) {
            tracing::warn!(
                event = "launcher.job",
                outcome = "passed_over",
                job = %job,
                "A Job has the pool's labels and is no attempt's. It is left alone."
            );
        }
        told.passed_over = passed_over;
        let mut unbegun = BTreeMap::new();
        for one in &seen.attempts {
            let Some(waits) = &one.unbegun else {
                continue;
            };
            let before = told.unbegun.get(waits).copied();
            let (since, mut is_told) = before.unwrap_or((now, false));
            if !is_told && now.duration_since(since) >= TOLD_AFTER {
                tell_of(one.held.attempt, waits);
                is_told = true;
            }
            unbegun.insert(waits.clone(), (since, is_told));
        }
        told.unbegun = unbegun;
    }
}

impl Launcher for ClusterLauncher {
    fn held(&self) -> Result<Vec<Held>, LauncherFailure> {
        let seen = self.runtime.block_on(self.seen())?;
        self.tell(&seen);
        Ok(seen.attempts.iter().map(|one| one.held).collect())
    }

    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure> {
        let (order, files) = given(claim)?;
        let session = self.sessions.session(&order).ok_or_else(|| {
            LauncherFailure::new("The order is of a kind that this release does not know.".into())
        })?;
        let made = self.make(claim.attempt_ref(), &session, &files);
        self.runtime.block_on(made)
    }

    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure> {
        let removed = self.runtime.block_on(self.end_all(&[attempt]));
        let mut failed = removed.unremoved.into_iter();
        failed.next().map_or(Ok(()), |one| Err(one.why))
    }

    fn remove_all(&self, attempts: &[AttemptRef], in_time: impl Fn() -> bool) -> Removed {
        if attempts.is_empty() || !in_time() {
            return Removed::default();
        }
        self.runtime.block_on(self.end_all(attempts))
    }
}

/// Returns the order that `claim` starts from, and the files of its attempt's Secret. The order is the one that its engine signed, in the text that it signed, so that what runs the attempt can check that again, by a key that the Secret does not hold.
///
/// # Errors
///
/// Returns that the claim holds no such text, or that it is another order than the one that the runner hands on beside it, or that it does not read.
fn given(claim: &HandedClaim) -> Result<(WorkOrder, SecretFiles), LauncherFailure> {
    let not_started = |why: &str| LauncherFailure::new(why.to_owned());
    let Some(signed) = &claim.signed_order else {
        return Err(not_started(
            "The claim holds no order that its engine signed, and a session in a cluster starts from no other.",
        ));
    };
    let written: Option<HandedOrder> = serde_json::from_str(&signed.text).ok();
    if written.as_ref() != Some(&claim.work_order) {
        return Err(not_started(
            "The order that the engine signed is not the one that the claim holds beside it.",
        ));
    }
    let order = claim.work_order.read();
    let order = order.map_err(|_| not_started("The order does not read."))?;
    let claimed = claim.claimed.map(|at| (CLAIMED, at.to_string()));
    let files = [
        (ORDER, signed.text.clone()),
        (KEY, signed.key.clone()),
        (SIGNATURE, signed.signature.clone()),
        (TOKEN, claim.attempt_token.as_str().to_owned()),
    ];
    let files = files
        .into_iter()
        .chain(claimed)
        .map(|(name, text)| (name.to_owned(), text.into_bytes()))
        .collect();
    Ok((order, SecretFiles::new(files)))
}

/// Whether `seen` has anything of `attempt`.
fn has(seen: &PoolSeen, attempt: AttemptRef) -> bool {
    seen.attempts.iter().any(|one| one.held.attempt == attempt)
}

/// Returns `failure` as the launcher's own: a lasting one, with its fix, where the cluster's says what a person is to look at.
fn failed(failure: &ClusterFailure) -> LauncherFailure {
    let sentence = failure.to_string();
    match failure.fix() {
        Some(fix) => LauncherFailure::lasting(sentence, fix),
        None => LauncherFailure::new(sentence),
    }
}

/// Writes one log line at `warn` where `answer`, what the cluster answered to `call`, is a failure, with its code. It ends here: what the launcher says to its runner is made from it, and is in no line.
fn tell_failed<T>(call: &str, answer: &Result<T, ClusterFailure>) {
    if let Err(failure) = answer {
        tracing::warn!(
            event = "launcher.call",
            outcome = "failed",
            call = %call,
            code = %failure.code(),
            "A call of the cluster failed."
        );
    }
}

/// Writes the log line of `waits`, which is of `attempt`, whose session has not begun.
fn tell_of(attempt: AttemptRef, waits: &Unbegun) {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    match waits {
        Unbegun::Podless(job) => tracing::warn!(
            event = "launcher.pod",
            outcome = "podless",
            card = %card,
            turn = %turn,
            attempt = %attempt,
            job = %job,
            "An attempt's Job has had no pod for ten minutes. The Job's events say why the cluster makes it none, as where a quota of the sessions' namespace leaves no room. It waits until its deadline, or until its turn is stopped."
        ),
        Unbegun::Waits(pod) => tracing::warn!(
            event = "launcher.pod",
            outcome = "untaken",
            card = %card,
            turn = %turn,
            attempt = %attempt,
            pod = %pod,
            "No machine took an attempt's pod in ten minutes. It waits until its Job's deadline, or until its turn is stopped: see that a machine of the sessions has room for it."
        ),
        Unbegun::Left(pod) => tracing::warn!(
            event = "launcher.pod",
            outcome = "left",
            card = %card,
            turn = %turn,
            attempt = %attempt,
            pod = %pod,
            "No machine took an attempt's pod, and somebody removed its Job, so nothing ends it. Remove the pod: until then no claim of its card is started."
        ),
        Unbegun::Taken(pod) => tracing::warn!(
            event = "launcher.pod",
            outcome = "unbegun",
            card = %card,
            turn = %turn,
            attempt = %attempt,
            pod = %pod,
            "A machine took an attempt's pod, and its session has not begun in ten minutes. Its image may still be on its way, where it is large and the machine is new to it. If it is not, see that it can be pulled and says its user by a number that is not 0, and that each Secret of its kind is there. Where the attempt's own Secret, of its Job's name, is not there, nobody makes it again: stop the turn. Its deadline ends the pod at the latest."
        ),
    }
}
