// SPDX-License-Identifier: Apache-2.0
//! A runner's calls of a cluster over a real connection, against a listener of the test's own: how often one is sent, and to whom. And the session that the launcher over a cluster has it run, started here as its Job says. They start no cluster. They stand here because a test of the runner's row may open no socket and start no program: the runner's own crate holds the calls over a cluster in memory.

use std::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::net::TcpListener;
use std::num::NonZeroU32;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::Output;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use client::{Stop, Unbelieved};
use runner::suite::attempt;
use runner::testing::{ClusterInMemory, ProgramOfAPool, sessions};
use runner::{
    Cluster, ClusterFailure, ClusterLauncher, ClusterPool, Finished, JobSeen, JobUid,
    Launcher as _, Making, Orders, PoolName, Runner, Sessions, Word,
};
use serde_json::json;
use tokio::runtime::{Builder, Runtime};
use wire::board::Seconds;
use wire::flow::{HandedClaim, WorkOrder};
use wire::{Code, Sample as _};

use super::scripted::{at, claimed, fronted, goes_on, how, paths};
use crate::calls::attempts::{FAR, signed};
use crate::cards::http::{Canned, answer, answered};
use crate::cards::tls::{breaking, vouched_for};
use crate::running::{Running, program};

/// Returns the runtime that a test's calls are made on.
fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

/// Returns the pool `main` of `acme`, whose sessions' namespace is `sessions`.
fn pool() -> ClusterPool {
    ClusterPool {
        namespace: "sessions".to_owned(),
        pool: PoolName {
            organisation: "acme".parse().unwrap(),
            id: "main".parse().unwrap(),
        },
    }
}

/// Returns the cluster at `address`, as the runner of that pool asks it.
fn cluster(address: &str) -> Cluster {
    Cluster::at(address, pool()).unwrap()
}

/// Returns the folder `name` of the test's own, empty.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Returns the folder `name` of the test's own, which holds `files` and which nobody may write, as a cluster shows a pod the files of a Secret.
fn mounted(name: &str, files: BTreeMap<String, Vec<u8>>) -> PathBuf {
    let folder = folder(name);
    for (name, content) in files {
        fs::write(folder.join(name), content).unwrap();
    }
    fs::set_permissions(&folder, Permissions::from_mode(0o555)).unwrap();
    folder
}

/// Has a runner make the Job of card 1's attempt in the cluster that `cluster` gives, and returns what that came to.
fn making(cluster: impl FnOnce() -> Cluster) -> Result<Making<JobUid>, ClusterFailure> {
    let sessions = sessions();
    let session = sessions.session(&WorkOrder::samples()[0]).unwrap();
    runtime().block_on(async { cluster().make_job(attempt(1), &session).await })
}

/// A call that makes a Job is sent once, though the cluster is busy: the library would send it again by itself, and where the first one made the Job after all, the answer to the second would say that its name is taken.
///
/// Scenario: a listener answers every call at 429, for as long as calls come, then one does at 503, and then one at 504; and a runner makes a Job in each.
///
/// Expected behavior:
/// - each listener heard one call, which makes a Job;
/// - each call fails as away, with the status.
#[test]
fn a_call_that_a_busy_cluster_turns_away_is_sent_once() {
    for code in [429, 503, 504] {
        let refusal = format!(
            r#"{{"kind":"Status","apiVersion":"v1","metadata":{{}},"status":"Failure","message":"busy","reason":"Busy","code":{code}}}"#
        );
        let busy = answer(&format!("{code} Busy"), &refusal);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (heard, calls) = mpsc::channel();
        // It ends with the test's process: nothing says that no other call comes.
        thread::spawn(move || {
            for connection in listener.incoming() {
                let asked = answered(&mut connection.unwrap(), busy);
                if heard.send(asked).is_err() {
                    return;
                }
            }
        });

        let made = making(|| cluster(&address));

        let first = calls.recv_timeout(Duration::from_secs(10)).unwrap();
        let first = String::from_utf8(first).unwrap();
        assert!(
            first.starts_with("POST /apis/batch/v1/namespaces/sessions/jobs"),
            "{first}"
        );
        let more = calls.try_iter().count();
        assert_eq!(more, 0, "{code}: calls that were heard after the first");
        let away = ClusterFailure::Away(format!("it answered {code}"));
        assert_eq!(made, Err(away));
    }
}

/// A cluster whose certificate no authority vouches for that the runner believes is sent nothing, and the call is told as one that was sent to nobody.
///
/// Scenario: a runner makes a Job in a cluster over TLS, whose certificate names its host and is signed by an authority of the test's own, which is none of the machine's.
///
/// Expected behavior:
/// - the call fails as unbelieved, for want of an authority;
/// - the cluster hears nothing of it.
#[test]
fn a_cluster_that_is_not_believed_is_sent_nothing() {
    let (answering, _) = vouched_for(answer("201 Created", "{}"));

    let made = making(|| cluster(&answering.address));

    let unbelieved = ClusterFailure::Unbelieved(Unbelieved::Authority);
    assert_eq!(made, Err(unbelieved));
    assert_eq!(answering.heard(), "");
}

/// A call whose connection breaks after its handshake is away, by whatever it breaks, since the cluster was believed and may have heard it: a making is never told as one that nobody heard, or the attempt of a Job that is there would be handed back.
///
/// Scenario: a runner makes a Job in a cluster that is believed, which reads the call whole over TLS and then writes a page of plain HTTP on the same connection, which is no TLS.
///
/// Expected behavior:
/// - the cluster heard the call, which makes a Job;
/// - the call fails as away.
#[test]
fn a_call_that_breaks_after_its_handshake_leaves_the_cluster_away() {
    let (breaking, root) = breaking();

    let made = making(|| Cluster::believing(&breaking.address, &root, pool()).unwrap());

    let asked = breaking.asked();
    assert!(
        asked.starts_with("post /apis/batch/v1/namespaces/sessions/jobs"),
        "{asked}"
    );
    assert!(matches!(made, Err(ClusterFailure::Away(_))), "{made:?}");
}

/// A cluster that is not believed ends its pool's runner, which is told what a person is to look at, and is sent nothing.
///
/// Scenario: a runner registers, and lists what its pool holds in a cluster over TLS, whose certificate is signed by an authority of the test's own, which is none of the machine's. Its caller has it retire after one round.
///
/// Expected behavior:
/// - the runner ended by itself with a refusal, `usage`, which says that no authority vouches for the certificate and that nothing was sent, with the fix to see the cluster's address, its authority, whether its certificate has ended and the machine's clock;
/// - the cluster hears nothing.
#[test]
fn a_cluster_that_is_not_believed_ends_a_runner_with_what_to_look_at() {
    let (answering, _) = vouched_for(answer("200 OK", "{}"));
    let runtime = runtime();
    let asked_by = {
        let _within = runtime.enter();
        cluster(&answering.address)
    };
    let launcher = ClusterLauncher::over(runtime, asked_by, sessions());
    let order = WorkOrder::samples().remove(0);
    let runner = Runner {
        id: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        pool: pool().pool,
        waits: Seconds::new(NonZeroU32::MIN),
        orders: Orders::Unchecked,
    };
    let program = ProgramOfAPool::new(runner.id.clone());
    let mut words = [Word::GoOn, Word::Retire].into_iter();

    let ended = runner.run(
        &program,
        &launcher,
        || order.not_after,
        |_| words.next().unwrap(),
    );

    let stop = Stop::new(
        Code::Usage,
        "What answered is not believed to be the cluster, and nothing was sent to it: no authority that the cluster gives its pods vouches for its certificate.",
        "See that `KUBERNETES_SERVICE_HOST` and `KUBERNETES_SERVICE_PORT` in the runner's pod are the address of the cluster's own API, with nothing before it that shows a certificate of its own; that `/var/run/secrets/kubernetes.io/serviceaccount/ca.crt` there holds the authority that signed that API's certificate; that this certificate has not ended, and have it renewed if it has; and that the clock of the pod's machine is right. Then start the runner again.",
    );
    assert_eq!(ended, Finished::Refused(Box::new(stop)));
    assert_eq!(answering.heard(), "");
}

/// One Job is read over a connection as it is from a cluster in memory: where a cluster says that there is none, there is none.
///
/// Scenario: a listener answers the read of card 1's Job at 404, as a cluster does.
///
/// Expected behavior:
/// - the Job is not there.
#[test]
fn a_job_that_a_cluster_does_not_have_is_not_there() {
    let refusal = r#"{"kind":"Status","apiVersion":"v1","metadata":{},"status":"Failure","message":"not found","reason":"NotFound","code":404}"#;
    let listener = Canned::answering(answer("404 Not Found", refusal));

    let seen = runtime().block_on(async { cluster(&listener.address).job(attempt(1)).await });

    assert_eq!(seen, Ok(JobSeen::NotThere));
}

/// A session of an attempt's, as its Job says it, whose programs a test starts on its own machine.
struct Session {
    /// The words that its container is started with.
    words: Vec<String>,
    /// The variables of its container, each that names a file of the folder that the session may write naming it in a folder of the test's.
    variables: Vec<(String, String)>,
    /// The folder that holds the files of its attempt's Secret, where each of its programs begins.
    order: PathBuf,
}

impl Session {
    /// Starts the built program in the session, by `words`, and returns what became of it.
    fn runs(&self, words: &[&str]) -> Output {
        let mut started = program(words);
        started
            .envs(self.variables.iter().cloned())
            .current_dir(&self.order);
        Running::spawn(&mut started).output()
    }

    /// Starts what its container runs, and returns what became of it.
    fn begins(&self) -> Output {
        let words: Vec<_> = self.words.iter().map(String::as_str).collect();
        self.runs(&words)
    }
}

/// Gives the folder of the Secret's files back the right to be written in when the session is dropped, so that whoever removes the folder of the tests' files can remove it too.
impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.order, Permissions::from_mode(0o755));
    }
}

/// Has the launcher over a cluster in memory start `claim`, whose sessions call the program at `address`, and returns the session that its Job says, whose folders are the test's own, named for `name`.
fn session_of(claim: &HandedClaim, address: &str, name: &str) -> Session {
    let cluster = ClusterInMemory::controlled();
    let runtime = runtime();
    let asked_by = {
        let _within = runtime.enter();
        cluster.asked_by(pool())
    };
    let sessions = Sessions {
        program: address.to_owned(),
        ..sessions()
    };
    let launcher = ClusterLauncher::over(runtime, asked_by, sessions);
    launcher.start(claim).unwrap();
    let files = cluster.begun(attempt(1)).remove(0);
    let job = cluster.asked().remove(0).body;
    let session = job.pointer("/spec/template/spec/containers/0").unwrap();
    let words = session["args"].as_array().unwrap().iter();
    let words = words.map(|word| word.as_str().unwrap().to_owned());
    let mounts = session["volumeMounts"].as_array().unwrap();
    let scratch = mounts.iter().find(|one| one["name"] == "scratch").unwrap();
    let scratch = scratch["mountPath"].as_str().unwrap();
    let own = folder(&format!("firstorder-session-{name}"));
    let variables = session["env"].as_array().unwrap().iter().map(|one| {
        let [name, value] = ["name", "value"].map(|part| one[part].as_str().unwrap());
        let value = match value.strip_prefix(scratch) {
            Some(file) => format!("{}{file}", own.display()),
            None => value.to_owned(),
        };
        (name.to_owned(), value)
    });
    Session {
        words: words.collect(),
        variables: variables.collect(),
        order: mounted(&format!("firstorder-order-{name}"), files),
    }
}

/// A session in a cluster works on the order that its Secret holds, in the text that the launcher was handed as signed, whatever a server says of another; and the program finds its Secret's files, its words and its variables by the names that the launcher gives them.
///
/// Scenario: the launcher over a cluster starts the claim of card 1's first attempt twice, in a cluster of its own each time: where the claim does not say when it was handed out, and where it was handed out years ago. The session of each is run here, as its Job says; and the server at the Job's address answers a read, of whatever it is asked, with the work order of card 2's.
///
/// Expected behavior:
/// - every call of both is card 1's, by the token of the claim: three reports and an end of the first, and one report and an end of the second;
/// - the first turn ended as completed, and the second over its deadline, which counts from its claim; and the program exits with 0 each time.
#[tokio::test]
async fn a_session_starts_from_the_order_that_was_mounted_for_it() {
    let long_ago = HandedClaim {
        claimed: Some(serde_json::from_value(json!("2020-01-01T00:00:00Z")).unwrap()),
        ..claimed()
    };
    for (claim, reports, ended) in [(claimed(), 3, "completed"), (long_ago, 1, "over_deadline")] {
        let (ran, asked) = fronted(goes_on(None), move |address, _| {
            session_of(&claim, address, "starts").begins()
        })
        .await;

        let calls = [vec![at("report"); reports], vec![at("end")]].concat();
        assert_eq!(paths(&asked), calls, "{ended}");
        let token = format!("Bearer {}", claimed().attempt_token.as_str());
        for (to, shown, _) in &asked {
            assert_eq!(shown, &token, "{to}");
        }
        assert_eq!(how(&asked), ended);
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    }
}

/// A command that a session in a cluster runs sends the token that its turn shows: that of the claim from the start, and a renewed one from when the turn was given it, though nothing of the attempt's Secret can be written.
///
/// Scenario: the launcher over a cluster starts the claim of card 1's first attempt twice, in a cluster of its own each time, and the session of each is run here, as its Job says: its turn to its end, whose first report is answered with no token, and then with one that ends later; and, in the same folders and with the same variables, `card show` of the turn's card.
///
/// Expected behavior:
/// - the turn of each ends, and the program exits with 0;
/// - the first session's command reads its turn's card by the token of the claim, and the second's by the one that the turn was given.
#[tokio::test]
async fn a_command_of_a_session_sends_the_token_that_its_turn_was_given_last() {
    let card = attempt(1).card.to_string();
    let [first, second] = ["2099-01-01T00:00:00Z", FAR].map(|ends| signed("acme", &card, ends));
    for (anew, shown) in [(None, &first), (Some(&*second), &second)] {
        let claim = HandedClaim {
            attempt_token: first.clone().try_into().unwrap(),
            ..claimed()
        };
        let card = card.clone();
        let (ran, asked) = fronted(goes_on(anew), move |address, _| {
            let session = session_of(&claim, address, "renews");
            let ran = session.begins();
            session.runs(&["card", "show", &card]);
            ran
        })
        .await;

        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let (to, by, _) = asked.last().unwrap();
        assert_eq!(to, &at("card").replacen("POST", "GET", 1));
        assert_eq!(by, &format!("Bearer {shown}"));
    }
}
