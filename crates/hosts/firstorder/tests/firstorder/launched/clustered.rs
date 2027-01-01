// SPDX-License-Identifier: Apache-2.0
//! A runner's calls of a cluster over a real connection, against a listener of the test's own: how often one is sent, and to whom. And the session that the launcher over a cluster has it run, started here as its Job says. They start no cluster. They stand here because a test of the runner's row may open no socket and start no program: the runner's own crate holds the calls over a cluster in memory.

use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Output;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use runner::suite::attempt;
use runner::testing::{ClusterInMemory, sessions};
use runner::{
    Cluster, ClusterFailure, ClusterLauncher, ClusterPool, JobSeen, JobUid, Launcher as _, Making,
    PoolName, Sessions,
};
use serde_json::json;
use tokio::runtime::{Builder, Runtime};
use wire::Sample as _;
use wire::flow::{HandedClaim, WorkOrder};

use super::scripted::{at, claimed, fronted, goes_on, how, paths};
use crate::cards::http::{Canned, answer, answered};
use crate::cards::tls::vouched_for;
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

/// Returns a folder of the test's own that holds `files`, as a cluster shows a pod the files of a Secret.
fn mounted(files: BTreeMap<String, Vec<u8>>) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("firstorder-mounted-order");
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (name, content) in files {
        fs::write(folder.join(name), content).unwrap();
    }
    folder
}

/// Has a runner make the Job of card 1's attempt in the cluster at `address`, and returns what that came to.
fn making(address: &str) -> Result<Making<JobUid>, ClusterFailure> {
    let sessions = sessions();
    let session = sessions.session(&WorkOrder::samples()[0]).unwrap();
    runtime().block_on(async { cluster(address).make_job(attempt(1), &session).await })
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

        let made = making(&address);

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

/// A cluster whose certificate no authority vouches for that the runner believes is sent nothing.
///
/// Scenario: a runner makes a Job in a cluster over TLS, whose certificate names its host and is signed by an authority of the test's own, which is none of the machine's.
///
/// Expected behavior:
/// - the call fails as away;
/// - the cluster hears nothing of it.
#[test]
fn a_cluster_that_is_not_believed_is_sent_nothing() {
    let (cluster, _) = vouched_for(answer("201 Created", "{}"));

    let made = making(&cluster.address);

    assert!(matches!(made, Err(ClusterFailure::Away(_))), "{made:?}");
    assert_eq!(cluster.heard(), "");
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

/// Has the launcher over a cluster in memory start `claim`, whose sessions call the program at `address`, and returns what became of the built program, started as the attempt's Job says: by its words and with its variables, in a folder that holds the files of the attempt's Secret.
fn session_of(claim: &HandedClaim, address: &str) -> Output {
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
    let words: Vec<_> = words.map(|word| word.as_str().unwrap()).collect();
    let variables = session["env"].as_array().unwrap().iter().map(|one| {
        let [name, value] = ["name", "value"].map(|part| one[part].as_str().unwrap());
        (name, value)
    });
    let mut started = program(&words);
    started.envs(variables).current_dir(mounted(files));
    Running::spawn(&mut started).output()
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
        let (ran, asked) =
            fronted(goes_on(None), move |address, _| session_of(&claim, address)).await;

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
