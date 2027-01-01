// SPDX-License-Identifier: Apache-2.0
//! The issuers that a cell trusts to say which workload a program is, held to their port's suite and to law 70 of `docs/spec/access.md`, against a stand-in on this machine that describes itself as a cluster does, and signs with keys of its own.

use std::sync::Arc;
use std::time::Duration;

use access_domain::sign_in::Issuer;
use access_domain::workload::WorkloadClaims;
use access_ports::suite::{self, Vouches, Vouching, claimed};
use access_ports::{Away, NotExchanged, Untrusted, Unvouched, WorkloadIssuers};
use firstorder_access_infrastructure::testing::issuer::{
    DESCRIPTION, EXCHANGE, KEYS, Signer, StandIn, answer, part, seconds,
};
use firstorder_access_infrastructure::{ClusterIssuers, Unbuilt};
use jiff::Timestamp;
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::time::Instant;

use super::Never;
use super::gate::{exchange, until};

/// Returns the issuer whose name is `name`.
fn named(name: &str) -> Issuer {
    Issuer::read(name).unwrap()
}

/// Returns the issuers of a cell that names those at `names`.
fn issuers(names: &[&str]) -> ClusterIssuers {
    ClusterIssuers::new(names.iter().map(|name| named(name))).unwrap()
}

/// Returns the claims of a token that `stand_in` gives the workload `runner`, for the audience `one`, at the suite's start.
fn runner(stand_in: &StandIn) -> Value {
    stand_in.workload("runner", "one", seconds(0))
}

/// Returns what `issuers` answer for `token`, which the issuer whose name is `name` is to have signed.
async fn vouched(
    issuers: &ClusterIssuers,
    name: &str,
    token: &str,
) -> Result<WorkloadClaims, Unvouched> {
    issuers.vouched(&named(name), token).await
}

/// The issuers under test, with the stand-in that they name, which lives as long as they do.
struct Cell {
    /// The stand-in.
    stand_in: StandIn,
    /// The issuers.
    issuers: ClusterIssuers,
}

impl WorkloadIssuers for Cell {
    async fn vouched(&self, issuer: &Issuer, token: &str) -> Result<WorkloadClaims, Unvouched> {
        self.issuers.vouched(issuer, token).await
    }
}

/// What the adapter's tests hand the suite: the key that signs, and a stand-in for the one issuer that the cell names, which does what a clause scripts.
struct OnTheStandIn(Signer);

impl Vouching for OnTheStandIn {
    type Issuers = Cell;

    async fn naming(&self, script: Vouches) -> (Cell, Issuer) {
        let stand_in = match script {
            Vouches::Truly | Vouches::Never => StandIn::of_a_cluster(&self.0).await,
            Vouches::Falsely => StandIn::of_a_cluster(&Signer::new("one")).await,
        };
        let name = match script {
            Vouches::Truly | Vouches::Falsely => stand_in.address(),
            // Nothing listens at this port.
            Vouches::Never => "http://127.0.0.1:1".to_owned(),
        };
        let issuers = issuers(&[&name]);
        (Cell { stand_in, issuers }, named(&name))
    }

    fn signed(&self, issuer: &Issuer, claims: &WorkloadClaims) -> String {
        let WorkloadClaims {
            subject,
            audiences,
            begins,
            issued,
            ends,
        } = claims;
        let second = |time| Timestamp::from(time).as_second();
        let mut said = json!({
            "iss": issuer.as_str(),
            "sub": subject.as_str(),
            "aud": audiences,
            "iat": second(*issued),
            "exp": second(*ends),
        });
        if let Some(begins) = begins {
            said["nbf"] = json!(second(*begins));
        }
        self.0.token(&said)
    }

    async fn asked(&self, issuers: &Cell) -> usize {
        let mut asked = 0;
        for at in [DESCRIPTION, KEYS, EXCHANGE] {
            asked += issuers.stand_in.times(at).await;
        }
        asked
    }
}

/// A token that the issuer signed says which workload shows it, and everything by which that is judged.
///
/// Scenario: the suite's clause of that name, on the stand-in, which signs each token with the one key that it publishes.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_issuers_token_says_which_workload_shows_it() {
    suite::an_issuers_token_says_which_workload_shows_it(&OnTheStandIn(Signer::new("one"))).await;
}

/// Nobody is asked for a token of another issuer than the one that is to have signed it, nor for one of an issuer that the cell does not name.
///
/// Scenario: the suite's clause of that name, on the stand-in, which counts what it is asked.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn nobody_is_asked_for_a_token_of_another_issuer_or_of_one_not_named() {
    let vouching = OnTheStandIn(Signer::new("one"));
    suite::nobody_is_asked_for_a_token_of_another_issuer_or_of_one_not_named(&vouching).await;
}

/// An issuer that is away and a token that another key than its own signed are told apart.
///
/// Scenario: the suite's clause of that name, on a port where nothing listens, and on a stand-in that publishes another key under the id of the one that signs.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_issuer_away_and_a_workloads_token_not_believed_are_told_apart() {
    let vouching = OnTheStandIn(Signer::new("one"));
    suite::an_issuer_away_and_a_workloads_token_not_believed_are_told_apart(&vouching).await;
}

/// Returns each token that gives no claims, with what it is and why it is not believed: `signer` is the key that `stand_in` publishes.
fn refused(stand_in: &StandIn, signer: &Signer) -> Vec<(&'static str, String, Untrusted)> {
    let changed = |name: &str, value: Option<Value>| {
        let mut claims = runner(stand_in);
        let members = claims.as_object_mut().unwrap();
        match value {
            Some(value) => members.insert(name.to_owned(), value),
            None => members.remove(name),
        };
        signer.token(&claims)
    };
    let whole = runner(stand_in).to_string();
    let header = |method: &str| json!({"alg": method, "kid": "one"}).to_string();
    let twice = whole.replacen('{', r#"{"sub":"other","#, 1);
    let unread = Untrusted::Unread;
    vec![
        (
            "signed by a key that the issuer does not publish",
            Signer::new("two").token(&runner(stand_in)),
            Untrusted::UnknownKey,
        ),
        (
            "signed by such a key, under the id of one that it publishes",
            Signer::new("one").token(&runner(stand_in)),
            Untrusted::Signature,
        ),
        (
            "with no signature",
            format!("{}.{}.", part(header("none")), part(&whole)),
            Untrusted::Unsigned,
        ),
        (
            "said to be signed by a method that the key is not of",
            signer.signs(&header("RS256"), &whole),
            Untrusted::Method,
        ),
        (
            "said to be signed by a symmetric method",
            signer.signs(&header("HS256"), &whole),
            Untrusted::Method,
        ),
        ("of two parts", "a.b".to_owned(), unread),
        (
            "with a claim written twice",
            signer.signs(&header("ES256"), &twice),
            unread,
        ),
        ("of no issuer", changed("iss", None), unread),
        ("of no subject", changed("sub", None), unread),
        (
            "of an empty subject",
            changed("sub", Some(json!(""))),
            unread,
        ),
        ("of no audience", changed("aud", None), unread),
        (
            "of an audience that is no text",
            changed("aud", Some(json!([1]))),
            unread,
        ),
        ("with no time of its issue", changed("iat", None), unread),
        ("with no end", changed("exp", None), unread),
        (
            "with an end that is a text",
            changed("exp", Some(json!("1"))),
            unread,
        ),
        (
            "that begins at a text",
            changed("nbf", Some(json!("1"))),
            unread,
        ),
        (
            "that begins at null",
            changed("nbf", Some(json!(null))),
            unread,
        ),
    ]
}

/// A workload's token that lacks one thing, or has one thing wrong, gives no claims to judge, by the code of what is wrong.
///
/// Scenario: a stand-in that publishes one key vouches for a whole token, and then is asked of each token of the table, each with one thing wrong.
///
/// Expected behavior:
/// - the whole token says the workload `runner`;
/// - each other is refused by the code that the table gives it.
#[tokio::test]
async fn a_workloads_token_with_one_thing_wrong_gives_no_claims() {
    let signer = Signer::new("one");
    let stand_in = StandIn::of_a_cluster(&signer).await;
    let name = stand_in.address();
    let issuers = issuers(&[&name]);

    let whole = vouched(&issuers, &name, &signer.token(&runner(&stand_in))).await;

    assert_eq!(whole.unwrap().subject, claimed().subject);
    for (what, token, why) in refused(&stand_in, &signer) {
        let told = vouched(&issuers, &name, &token).await;

        assert_eq!(told, Err(Unvouched::Untrusted(why)), "{what}");
    }
}

/// An issuer that signs nobody in, as a cluster's is, vouches for its workloads all the same, is asked for nothing but its description and its keys, and signs nobody in.
///
/// Scenario: a stand-in that gives no address where a code is exchanged, and as the one where people sign in a text that is no address, is asked of two tokens; then it is asked to sign somebody in, as the one issuer of a cell. Then, each time by a reader of its own, it is asked of a token while it says another's name of itself, while it gives its keys an address of `http` on another machine, and while it says nothing of its keys.
///
/// Expected behavior:
/// - each of the two tokens is vouched for, by one asking of each of the two addresses in all;
/// - as whom people sign in at, it is away until somebody mends it;
/// - so it is in each of the last three.
#[tokio::test]
async fn a_cluster_that_signs_nobody_in_is_asked_for_its_keys_alone() {
    let signer = Signer::new("one");
    let stand_in = StandIn::of_a_cluster(&signer).await;
    let name = stand_in.address();
    let token = signer.token(&runner(&stand_in));
    let cell = issuers(&[&name]);

    for _ in 0..2 {
        assert!(vouched(&cell, &name, &token).await.is_ok());
    }
    let mut asked = Vec::new();
    for at in [DESCRIPTION, KEYS, EXCHANGE] {
        asked.push(stand_in.times(at).await);
    }
    assert_eq!(asked, [1, 1, 0]);
    let unreadable = Away::Unreadable;
    assert_eq!(
        exchange(&stand_in.issuer()).await,
        Err(NotExchanged::Away(unreadable))
    );

    for (member, said) in [
        ("issuer", json!("https://other.example")),
        ("jwks_uri", json!("http://keys.example/keys")),
        ("jwks_uri", Value::Null),
    ] {
        let mut described = stand_in.described();
        described[member] = said.clone();
        stand_in.answers(DESCRIPTION, answer(200, &described));

        let told = vouched(&issuers(&[&name]), &name, &token).await;

        assert_eq!(told, Err(Unvouched::Away(unreadable)), "{member}: {said}");
    }
}

/// A key that a cluster publishes since its keys were read signs its workloads' tokens at once.
///
/// Scenario: a stand-in vouches for a token by its one key; then it publishes a second beside it, and is asked of a token that the second signed.
///
/// Expected behavior:
/// - both tokens are vouched for;
/// - the keys were asked for twice.
#[tokio::test]
async fn a_clusters_key_published_since_is_found() {
    let [one, two] = ["one", "two"].map(Signer::new);
    let stand_in = StandIn::of_a_cluster(&one).await;
    let name = stand_in.address();
    let cell = issuers(&[&name]);

    let first = vouched(&cell, &name, &one.token(&runner(&stand_in))).await;
    stand_in.publishes(&[one.published(), two.published()]);
    let second = vouched(&cell, &name, &two.token(&runner(&stand_in))).await;

    assert!(first.is_ok(), "{first:?}");
    assert!(second.is_ok(), "{second:?}");
    assert_eq!(stand_in.times(KEYS).await, 2);
}

/// A key that a cluster has withdrawn is believed for an hour at the most after the cluster published it last, though no token names another key meanwhile: so whoever took it can sign for the cluster's workloads no longer.
///
/// Scenario: a stand-in vouches for a token by its one key, and then publishes another in its place. The same token is shown again a second before an hour has passed since the stand-in was first asked, and then an hour after it was first vouched for.
///
/// Expected behavior:
/// - a second before the hour, the token is vouched for, and nothing was asked for it;
/// - at the hour, it is refused as of an unknown key, and the description and the keys were read again: the keys twice, as of any token of a key that is not among those just read.
#[tokio::test]
async fn a_key_that_a_cluster_withdrew_is_believed_for_an_hour_at_most() {
    let [withdrawn, next] = ["withdrawn", "next"].map(Signer::new);
    let stand_in = StandIn::of_a_cluster(&withdrawn).await;
    let name = stand_in.address();
    let (cell, token) = (issuers(&[&name]), withdrawn.token(&runner(&stand_in)));
    let asked = Instant::now();
    vouched(&cell, &name, &token).await.unwrap();
    let first = Instant::now();
    stand_in.publishes(&[next.published()]);

    until(asked + Duration::from_secs(3599)).await;
    let before = vouched(&cell, &name, &token).await;
    let held = [
        stand_in.times(DESCRIPTION).await,
        stand_in.times(KEYS).await,
    ];
    until(first + Duration::from_secs(3600)).await;
    let over = vouched(&cell, &name, &token).await;
    let read = [
        stand_in.times(DESCRIPTION).await,
        stand_in.times(KEYS).await,
    ];

    assert!(before.is_ok(), "{before:?}");
    assert_eq!(held, [1, 1]);
    assert_eq!(over, Err(Unvouched::Untrusted(Untrusted::UnknownKey)));
    assert_eq!(read, [2, 3]);
}

/// A cluster that does not answer within ten seconds is away, whichever of its two addresses is silent, so that whoever is called waits no longer for it.
///
/// Scenario: two stand-ins, one silent at its description and one at its keys, are each asked of a token; once the silent address is asked, the test's clock runs on to the next instant that anything waits for.
///
/// Expected behavior:
/// - each is told as unreachable, ten seconds after it was asked.
#[tokio::test]
async fn a_cluster_silent_for_ten_seconds_is_away() {
    for silent in [DESCRIPTION, KEYS] {
        let signer = Signer::new("one");
        let stand_in = StandIn::of_a_cluster(&signer).await;
        let heard = Arc::new(Notify::new());
        stand_in
            .answers_first(silent, Never(Arc::clone(&heard)))
            .await;
        let name = stand_in.address();
        let (cell, token) = (issuers(&[&name]), signer.token(&runner(&stand_in)));
        let began = Instant::now();

        let (told, ()) = tokio::join!(vouched(&cell, &name, &token), async {
            heard.notified().await;
            tokio::time::pause();
        });

        let unreachable = Unvouched::Away(Away::Unreachable);
        assert_eq!(told, Err(unreachable), "{silent}");
        assert_eq!(began.elapsed().as_secs(), 10, "{silent}");
        tokio::time::resume();
    }
}

/// Each issuer that a cell names is read by itself, however often it is named, and vouches for its own tokens alone.
///
/// Scenario: a cell names two stand-ins, the first of them twice, which have a key of one id each; each is asked of a token of its own, and the second of one that says it is of the second and that the first's key signed. Then a cell is built that names an issuer of `http` on another machine beside one of `https`, and one that names none.
///
/// Expected behavior:
/// - each vouches for its own token, and the second does not believe the last;
/// - each was asked once for its description;
/// - the issuer that anyone could answer for is refused for its address, and a cell that names none is built.
#[tokio::test]
async fn each_issuer_that_is_named_has_one_reader() {
    let (one, two) = (Signer::new("one"), Signer::new("one"));
    let first = StandIn::of_a_cluster(&one).await;
    let second = StandIn::of_a_cluster(&two).await;
    let names = [first.address(), second.address()];
    let cell = issuers(&[&names[0], &names[1], &names[0]]);

    let own = [
        vouched(&cell, &names[0], &one.token(&runner(&first))).await,
        vouched(&cell, &names[1], &two.token(&runner(&second))).await,
    ];
    let signed_by_the_first = vouched(&cell, &names[1], &one.token(&runner(&second))).await;

    assert!(own.iter().all(Result::is_ok), "{own:?}");
    let signature = Unvouched::Untrusted(Untrusted::Signature);
    assert_eq!(signed_by_the_first, Err(signature));
    for stand_in in [&first, &second] {
        assert_eq!(stand_in.times(DESCRIPTION).await, 1);
    }
    let anyones = ["https://cluster.example", "http://cluster.example"].map(named);
    assert_eq!(ClusterIssuers::new(anyones).err(), Some(Unbuilt::Address));
    assert_eq!(ClusterIssuers::new([]).err(), None);
}
