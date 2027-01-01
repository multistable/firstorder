// SPDX-License-Identifier: Apache-2.0
//! Whether a call is its pool's own where its text is of the form that an issuer signs, over the program's own store and issuers that answer as a test says: what it comes to, whom it asks, and the one log line of each that is not proven.

use std::collections::BTreeSet;
use std::future::{Future, ready};
use std::sync::Mutex;

use access_domain::sign_in::{Issuer, Subject};
use access_domain::workload::WorkloadClaims;
use access_ports::{Away, Untrusted, Unvouched, WorkloadIssuers};
use flow_application::{Failure, Pool, PoolCalls as _, PoolParts, Proof, Proving};
use flow_infrastructure::PostgresPools;
use serde_json::{Value, json};

use super::super::super::{at, micros};
use super::{Given, begun};
use crate::by_hand::{made, pool};
use crate::captured::Captured;

/// The name of the issuer that the pool `own` is kept with.
const ISSUER: &str = "https://cluster.test";

/// The subject that the pool `own` is kept with.
const SUBJECT: &str = "system:serviceaccount:turns:runner";

/// What a call shows, which these issuers read nothing of.
const SHOWN: &str = "Tapirhead.Tapirclaims.Tapirsignature";

/// Issuers that answer of every text what the test says, and note whom they were asked for, and of what text.
struct Vouching {
    /// What they answer.
    answer: Result<WorkloadClaims, Unvouched>,
    /// Each issuer and text that they were asked of, the first first.
    asked: Mutex<Vec<(String, String)>>,
}

impl WorkloadIssuers for &Vouching {
    fn vouched(
        &self,
        issuer: &Issuer,
        token: &str,
    ) -> impl Future<Output = Result<WorkloadClaims, Unvouched>> + Send {
        let asked = (issuer.as_str().to_owned(), token.to_owned());
        self.asked.lock().unwrap().push(asked);
        ready(self.answer.clone())
    }
}

/// Returns the claims of a token of the pool `own`'s runner (of a pool), issued at the tests' epoch, that ends at the second `ends`.
fn claimed(ends: u32) -> WorkloadClaims {
    WorkloadClaims {
        subject: Subject::read(SUBJECT).unwrap(),
        audiences: BTreeSet::from(["firstorder:local/pool/own".to_owned()]),
        begins: None,
        issued: at(0),
        ends: at(ends),
    }
}

/// Returns the claims of [`claimed`] for the audience `audience` in the place of the pool's own.
fn for_another(audience: &str) -> WorkloadClaims {
    WorkloadClaims {
        audiences: BTreeSet::from([audience.to_owned()]),
        ..claimed(7)
    }
}

/// Asks what [`SHOWN`] proves of a call of the pool `id`, at 6 s, where the issuers answer `answer`; and returns it with each issuer that was asked.
async fn proving(
    given: &Given<'_>,
    id: &str,
    answer: Result<WorkloadClaims, Unvouched>,
) -> (Result<Proving, Failure>, Vec<(String, String)>) {
    let both = given.both();
    let vouching = Vouching {
        answer,
        asked: Mutex::new(Vec::new()),
    };
    let parts = PoolParts {
        organisation: both.organisation.clone(),
        access: both.access(),
        board: both.board(6),
        pools: PostgresPools::new(both.bound().fixed(micros(6))),
        means: given,
        signatures: given,
        issuers: &vouching,
    };
    let proven = parts.proven(&id.parse().unwrap(), SHOWN).await;
    (proven, vouching.asked.into_inner().unwrap())
}

/// Returns the pool `id`, which a token that [`ISSUER`] signs for `subject` proves.
fn issued(id: &str, subject: &str) -> Pool {
    Pool {
        proof: Proof::Issued {
            issuer: ISSUER.to_owned(),
            subject: subject.to_owned(),
        },
        ..pool(id, 1)
    }
}

/// Returns each log line of a pool that was not proven among `lines`, without the time at which it was written.
fn unproven(lines: &[String]) -> Vec<Value> {
    lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "flow.pool_proof")
        .map(|mut line| {
            line.as_object_mut().unwrap().remove("timestamp").unwrap();
            line
        })
        .collect()
}

/// A call of a pool that is kept with an issuer and a subject is proven by that workload's token alone, for that pool's audience and while the token lasts by the store's time; and each that is not proven is one log line, which says the case, and nothing of the token.
///
/// Scenario: `local` has the pool `own`, which a token that an issuer signs for one subject proves, the pool `main`, which a pool token proves, and no pool `none`. The store's time is 6 s. Calls of `own` show a text of which the issuers say, in turn, that it is the subject's, for `own`'s audience, and ends at 7 s; the same, but that it ends at 6 s; that it is for the audience of the pool `main`, and for that of the pool `own` of `beta`; that it is of another subject; that the cell does not name the issuer; that another issuer gave it; that its signature is wrong; that the issuer does not answer; and that it answers as no issuer does. Then a call of `main` and one of `none` show the text of which the issuers would say the first.
///
/// Expected behavior:
/// - the first alone is proven, and is no log line;
/// - the two of an issuer that is away come to `Away`, and each other to `Refused`;
/// - each of these is one log line, with the organisation, the pool and the case's code: `info` for a refusal; `warn` where it does not answer and `error` where it answers as no issuer does, both as `failed`;
/// - no line of the log, of whatever event, holds a part of the text, the subject or the issuer's name;
/// - the pool's own issuer was asked of the text for each call of `own`, and nobody for the two others.
#[tokio::test]
async fn a_pools_call_is_proven_by_its_own_workloads_token_and_each_refusal_is_one_line() {
    let (both, lease) = begun(1).await;
    made(&both.bound(), &issued("own", SUBJECT)).await.unwrap();
    let given = Given::new(&both, lease);
    let another = WorkloadClaims {
        subject: Subject::read("system:serviceaccount:turns:other").unwrap(),
        ..claimed(7)
    };
    let away = |away| Err(Unvouched::Away(away));
    let cases = [
        ("own", Ok(claimed(7))),
        ("own", Ok(claimed(6))),
        ("own", Ok(for_another("firstorder:local/pool/main"))),
        ("own", Ok(for_another("firstorder:beta/pool/own"))),
        ("own", Ok(another)),
        ("own", Err(Unvouched::Unnamed)),
        ("own", Err(Unvouched::Elsewhere)),
        ("own", Err(Unvouched::Untrusted(Untrusted::Signature))),
        ("own", away(Away::Unreachable)),
        ("own", away(Away::Unreadable)),
        ("main", Ok(claimed(7))),
        ("none", Ok(claimed(7))),
    ];
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().json().flatten_event(true);
        logger.with_writer(kept).finish()
    });

    let mut came_to = Vec::new();
    let mut asked = Vec::new();
    for (id, answer) in cases {
        let (proven, whom) = proving(&given, id, answer).await;
        came_to.push(proven.unwrap());
        asked.push(whom);
    }
    let lines = logged.lines();
    drop(logged);
    both.remove().await;

    let mut expected = [Proving::Refused; 12];
    expected[0] = Proving::Proven;
    expected[8] = Proving::Away;
    expected[9] = Proving::Away;
    assert_eq!(came_to, expected);
    let mut whom = vec![vec![(ISSUER.to_owned(), SHOWN.to_owned())]; 10];
    whom.extend([vec![], vec![]]);
    assert_eq!(asked, whom);
    let told = [
        ("INFO", "refused", "own", "token_ended"),
        ("INFO", "refused", "own", "token_audience"),
        ("INFO", "refused", "own", "token_audience"),
        ("INFO", "refused", "own", "token_subject"),
        ("INFO", "refused", "own", "issuer_not_named"),
        ("INFO", "refused", "own", "token_issuer"),
        ("INFO", "refused", "own", "token_signature"),
        ("WARN", "failed", "own", "issuer_unreachable"),
        ("ERROR", "failed", "own", "issuer_unreadable"),
        ("INFO", "refused", "main", "pool_token"),
        ("INFO", "refused", "none", "no_pool"),
    ]
    .map(|(level, outcome, pool, code)| {
        json!({
            "level": level,
            "event": "flow.pool_proof",
            "outcome": outcome,
            "org": "local",
            "pool": pool,
            "code": code,
            "target": "firstorder_flow_application::pool::proven",
        })
    });
    for hidden in SHOWN.split('.').chain([SUBJECT, ISSUER]) {
        let holds = lines.iter().find(|line| line.contains(hidden));
        assert_eq!(holds, None, "{hidden}");
    }
    assert_eq!(unproven(&lines), told);
}

/// A pool whose kept subject is none that an issuer gives is a failure of the store's own, so that its runner (of a pool) is told of no token, and nobody is asked.
///
/// Scenario: `local` keeps the pool `own` with a subject of 256 characters, one more than a subject holds, and a call of it shows a text.
///
/// Expected behavior:
/// - the call fails as a store that keeps what does not read, by a sentence that names the pool and nothing of what it keeps;
/// - no issuer was asked.
#[tokio::test]
async fn a_pool_whose_kept_subject_does_not_read_is_a_failure() {
    let (both, lease) = begun(1).await;
    let pool = issued("own", &"s".repeat(256));
    made(&both.bound(), &pool).await.unwrap();

    let (proven, asked) = proving(&Given::new(&both, lease), "own", Ok(claimed(7))).await;
    both.remove().await;

    let sentence = "The pool `own` keeps an issuer or a subject that does not read.".to_owned();
    let corrupt = flow_ports::Failure::Corrupt(sentence);
    assert_eq!(proven, Err(Failure::Flow(corrupt)));
    assert_eq!(asked, []);
}
