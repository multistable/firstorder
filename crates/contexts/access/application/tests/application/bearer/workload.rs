// SPDX-License-Identifier: Apache-2.0
//! Whether whoever calls is the workload that is expected, on issuers that a test answers for: what they say is judged by the time that is handed in, and each way in which it is not the workload has a word for the log.

use std::collections::BTreeSet;
use std::future::{Future, ready};
use std::sync::Mutex;

use access_domain::workload::{NotTheWorkload, WorkloadClaims};
use access_ports::suite::{at, claimed};
use firstorder_access_application::{
    Away, IssuerName, NotWorkload, Untrusted, Unvouched, Workload, WorkloadIssuers, is_workload,
};

/// The issuers that a test answers for: they say the same of each token, and keep what they were asked.
struct Says {
    /// What they say.
    told: Result<WorkloadClaims, Unvouched>,
    /// The issuer and the token of each question, in order.
    asked: Mutex<Vec<(String, String)>>,
}

impl WorkloadIssuers for Says {
    fn vouched(
        &self,
        issuer: &IssuerName,
        token: &str,
    ) -> impl Future<Output = Result<WorkloadClaims, Unvouched>> + Send {
        let asked = (issuer.as_str().to_owned(), token.to_owned());
        self.asked.lock().unwrap().push(asked);
        ready(self.told.clone())
    }
}

/// Returns the claims of the suite's workload `runner`, for the one audience `one`.
fn runner() -> WorkloadClaims {
    WorkloadClaims {
        audiences: BTreeSet::from(["one".to_owned()]),
        ..claimed()
    }
}

/// Returns whether whoever shows `a.b.c` is the workload `runner` of the issuer `https://cluster.example`, for the audience `one`, `seconds` after the suite's start, where the issuers say `told`; with what they were asked.
async fn judged(
    told: Result<WorkloadClaims, Unvouched>,
    seconds: i64,
) -> (Result<(), NotWorkload>, Vec<(String, String)>) {
    let issuers = Says {
        told,
        asked: Mutex::new(Vec::new()),
    };
    let workload = Workload {
        issuer: IssuerName::read("https://cluster.example").unwrap(),
        subject: runner().subject,
        audience: "one".to_owned(),
    };
    let judged = is_workload(&issuers, "a.b.c", &workload, at(seconds, 0)).await;
    (judged, issuers.asked.into_inner().unwrap())
}

/// Whoever calls is the workload that is expected where its own issuer vouches for what they show, and what that says is judged by the time that is handed in; and each way in which it is not has a word of its own.
///
/// Scenario: the issuers vouch for the workload's own claims, which end an hour and a second after the suite's start, and whoever shows them is judged a second before that, and then at it; then the issuers vouch for nothing, in each way that there is; and the word of each way, and of each way in which claims are not the workload's, is asked for.
///
/// Expected behavior:
/// - the first is the workload, and the second is not, since its token has ended;
/// - the workload's issuer was asked once each time, of the token as it was shown;
/// - what the issuers do not vouch for is told as they told it;
/// - the words are these, and no two are one.
#[tokio::test]
async fn a_workload_is_what_its_issuer_and_its_claims_say() {
    let once = [("https://cluster.example".to_owned(), "a.b.c".to_owned())];
    let ended = NotWorkload::Claims(NotTheWorkload::Ended);
    for (seconds, expected) in [(3_600, Ok(())), (3_601, Err(ended))] {
        let (judged, asked) = judged(Ok(runner()), seconds).await;
        assert_eq!(judged, expected);
        assert_eq!(asked, once);
    }

    let unvouched = [
        (Unvouched::Elsewhere, "token_issuer"),
        (Unvouched::Unnamed, "issuer_not_named"),
        (Unvouched::Away(Away::Unreachable), "issuer_unreachable"),
        (Unvouched::Away(Away::Unreadable), "issuer_unreadable"),
        (Unvouched::Untrusted(Untrusted::Unread), "token_unread"),
        (Unvouched::Untrusted(Untrusted::Unsigned), "token_unsigned"),
        (Unvouched::Untrusted(Untrusted::Method), "token_method"),
        (
            Unvouched::Untrusted(Untrusted::UnknownKey),
            "token_unknown_key",
        ),
        (
            Unvouched::Untrusted(Untrusted::SeveralKeys),
            "token_several_keys",
        ),
        (
            Unvouched::Untrusted(Untrusted::Signature),
            "token_signature",
        ),
        (
            Unvouched::Untrusted(Untrusted::NotIdentity),
            "token_not_identity",
        ),
    ];
    for (why, word) in unvouched {
        let (judged, _) = judged(Err(why), 0).await;
        assert_eq!(judged, Err(NotWorkload::Unvouched(why)));
        assert_eq!(NotWorkload::from(why).word(), word);
    }
    let claims = [
        (NotTheWorkload::Subject, "token_subject"),
        (NotTheWorkload::Audience, "token_audience"),
        (NotTheWorkload::Ended, "token_ended"),
        (NotTheWorkload::Ahead, "token_ahead"),
        (NotTheWorkload::Early, "token_early"),
        (NotTheWorkload::Lasting, "token_lasting"),
    ];
    for (why, word) in claims {
        assert_eq!(NotWorkload::from(why).word(), word);
    }
}
