// SPDX-License-Identifier: Apache-2.0
//! A runner's calls of a cluster over a real connection, against a listener of the test's own: how often one is sent, and to whom. They start no program and no cluster. They stand here because a test of the runner's row may open no socket: the runner's own crate holds the calls over a cluster in memory.

use std::net::TcpListener;
use std::num::NonZeroU32;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use runner::suite::attempt;
use runner::{Cluster, ClusterFailure, ClusterPool, JobSeen, JobSession, JobUid, Making};
use tokio::runtime::{Builder, Runtime};
use wire::board::Seconds;

use crate::cards::http::{Canned, answer, answered};
use crate::cards::tls::vouched_for;

/// Returns the runtime that a test's calls are made on.
fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

/// Returns the cluster at `address`, as the runner of the pool `main` of `acme` asks it.
fn cluster(address: &str) -> Cluster {
    let pool = ClusterPool {
        namespace: "sessions".to_owned(),
        organisation: "acme".parse().unwrap(),
        pool: "main".parse().unwrap(),
    };
    Cluster::at(address, pool).unwrap()
}

/// Has a runner make the Job of card 1's attempt in the cluster at `address`, and returns what that came to.
fn making(address: &str) -> Result<Making<JobUid>, ClusterFailure> {
    let session = JobSession {
        image: "registry.example/sessions/build".to_owned(),
        longest: Seconds::new(NonZeroU32::new(60).unwrap()),
    };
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
