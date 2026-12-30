// SPDX-License-Identifier: Apache-2.0
//! The readings of what an issuer says of itself, its description and its keys: when one is begun, who waits for it and for how long, and what stands after it.

use access_ports::suite::asked;
use access_ports::{Away, Issuer as _, Untrusted};
use firstorder_access_infrastructure::OpenIdIssuer;
use tokio::time::Instant;
use wiremock::ResponseTemplate;

use super::stand_in::{self, DESCRIPTION, Gate, KEYS, Question, Signer, StandIn, exchange, later};

/// A key that the issuer has published since its keys were read is found by one more read, and the description is never read again.
///
/// Scenario: a stand-in gives a token of its one key, then publishes a second key in its place and gives two tokens of that one.
///
/// Expected behavior:
/// - each of the three tokens gives its claims;
/// - the keys were read twice, and the description once.
#[tokio::test]
async fn a_key_published_since_is_found_by_one_more_read() {
    let (first, second) = (Signer::new("one"), Signer::new("two"));
    let stand_in = StandIn::publishing(&[first.published()]).await;
    let issuer = stand_in.issuer();
    stand_in.gives(&first.token(&stand_in.claims()));

    let before = exchange(&issuer).await;
    stand_in.publishes(&[second.published()]);
    stand_in.gives(&second.token(&stand_in.claims()));
    let after = [exchange(&issuer).await, exchange(&issuer).await];

    assert!(before.is_ok(), "{before:?}");
    assert!(after.iter().all(Result::is_ok), "{after:?}");
    assert_eq!(stand_in.times(KEYS).await, 2);
    assert_eq!(stand_in.times(DESCRIPTION).await, 1);
}

/// A key that the issuer does not publish is asked for once a minute at most, however many tokens name one.
///
/// Scenario: a stand-in gives tokens of three keys that it does not publish, the first two at once, the third 50 seconds later, and the first again 10 seconds after that.
///
/// Expected behavior:
/// - each is refused as of an unknown key;
/// - the keys were read twice for the first token, as they were not held yet, not again for the second and the third, and once more for the last.
#[tokio::test]
async fn an_unknown_key_is_asked_for_once_a_minute_at_most() {
    let stand_in = StandIn::publishing(&[Signer::new("one").published()]).await;
    let issuer = stand_in.issuer();
    let mut read = Vec::new();

    for (id, wait) in [("two", 0), ("three", 0), ("four", 50), ("two", 10)] {
        later(wait).await;
        stand_in.gives(&Signer::new(id).token(&stand_in.claims()));
        let told = exchange(&issuer).await;
        assert_eq!(told, Err(Untrusted::UnknownKey.into()), "{id}");
        read.push(stand_in.times(KEYS).await);
    }

    assert_eq!(read, [2, 2, 2, 3]);
}

/// Where the keys cannot be read again, nobody knows whether the issuer publishes the key that a token names, so the issuer is away and the token is not refused.
///
/// Scenario: a stand-in that gave its keys once answers 503 for them, and gives two tokens of a key that it did not publish then; a minute later it publishes that key.
///
/// Expected behavior:
/// - the first two find the issuer unreachable, by one read of the keys between them;
/// - the token gives its claims a minute later.
#[tokio::test]
async fn an_unknown_key_that_cannot_be_asked_for_is_an_issuer_away() {
    let (first, second) = (Signer::new("one"), Signer::new("two"));
    let stand_in = StandIn::publishing(&[first.published()]).await;
    let issuer = stand_in.issuer();
    stand_in.gives(&first.token(&stand_in.claims()));
    exchange(&issuer).await.unwrap();
    stand_in.answers(KEYS, ResponseTemplate::new(503));
    stand_in.gives(&second.token(&stand_in.claims()));

    let away = [exchange(&issuer).await, exchange(&issuer).await];
    let read = stand_in.times(KEYS).await;
    stand_in.publishes(&[second.published()]);
    later(60).await;
    let back = exchange(&issuer).await;

    let unreachable = Err(Away::Unreachable.into());
    assert_eq!(away, [unreachable.clone(), unreachable]);
    assert_eq!(read, 2);
    assert!(back.is_ok(), "{back:?}");
}

/// An issuer that names no key and changes its one key is signed in by still: a token that the one key did not sign may be of a later one.
///
/// Scenario: a stand-in publishes one key with no id and gives a token of it that names none; then it publishes another in its place, and gives such a token of that one; then it gives one of a third that it does not publish.
///
/// Expected behavior:
/// - the first two tokens give their claims, by two readings of the keys;
/// - the third is refused for its signature, and no reading more is begun for it within the minute.
#[tokio::test]
async fn an_issuer_that_names_no_key_may_change_it() {
    let stand_in = StandIn::publishing(&[]).await;
    let issuer = stand_in.issuer();
    let claims = stand_in.claims().to_string();
    let unnamed = |signer: &Signer| {
        let mut key = signer.published();
        key.as_object_mut().unwrap().remove("kid");
        (key, signer.signs(r#"{"alg":"ES256"}"#, &claims))
    };

    for signer in [Signer::new("one"), Signer::new("two")] {
        let (key, token) = unnamed(&signer);
        stand_in.publishes(&[key]);
        stand_in.gives(&token);
        let told = exchange(&issuer).await;
        assert!(told.is_ok(), "{told:?}");
    }
    stand_in.gives(&unnamed(&Signer::new("three")).1);
    let third = exchange(&issuer).await;

    assert_eq!(third, Err(Untrusted::Signature.into()));
    assert_eq!(stand_in.times(KEYS).await, 2);
}

/// A token that names a key that is held, and that this key did not sign, has the keys read no second time: its key is there, and says no.
///
/// Scenario: a stand-in gives a token that another key signed under the id of its own.
///
/// Expected behavior:
/// - it is refused for its signature;
/// - the keys were read once.
#[tokio::test]
async fn a_token_that_its_own_key_did_not_sign_is_refused_at_once() {
    let stand_in = StandIn::publishing(&[Signer::new("one").published()]).await;
    stand_in.gives(&Signer::new("one").token(&stand_in.claims()));

    let told = exchange(&stand_in.issuer()).await;

    assert_eq!(told, Err(Untrusted::Signature.into()));
    assert_eq!(stand_in.times(KEYS).await, 1);
}

/// An answer that is no set of keys leaves the keys that are held as they were, and says of an unknown key only that nobody knows.
///
/// Scenario: a stand-in that gave its key once answers for its keys by 200 and a page, and gives a token of a key that it did not publish, and then one of the key that it did.
///
/// Expected behavior:
/// - the first finds the issuer unreadable;
/// - the second gives its claims.
#[tokio::test]
async fn an_answer_that_is_no_set_of_keys_takes_no_key_away() {
    let (first, second) = (Signer::new("one"), Signer::new("two"));
    let stand_in = StandIn::publishing(&[first.published()]).await;
    let issuer = stand_in.issuer();
    let held = first.token(&stand_in.claims());
    stand_in.gives(&held);
    exchange(&issuer).await.unwrap();
    let page = ResponseTemplate::new(200).set_body_raw("<html></html>", "text/html");
    stand_in.answers(KEYS, page);

    stand_in.gives(&second.token(&stand_in.claims()));
    let unknown = exchange(&issuer).await;
    stand_in.gives(&held);
    let known = exchange(&issuer).await;

    assert_eq!(unknown, Err(Away::Unreadable.into()));
    assert!(known.is_ok(), "{known:?}");
}

/// Returns a stand-in that has its codes and its keys asked for at a gate, that gate, and the issuer under test, which holds the key of `signer` by one reading.
async fn holding(signer: &Signer) -> (StandIn, Gate, OpenIdIssuer) {
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let gate = Gate::before(&stand_in).await;
    stand_in.describes(&gate, &["token_endpoint", "jwks_uri"]);
    stand_in.gives(&signer.token(&stand_in.claims()));
    let issuer = stand_in.issuer();
    gate.open(exchange(&issuer)).await.unwrap();
    (stand_in, gate, issuer)
}

/// Lets one exchange through `gate`, and holds the question after it, which is for the keys.
async fn keys_asked(gate: &Gate) -> Question {
    gate.asked().await.passes().await;
    gate.asked().await
}

/// A reading is the program's own: whoever began it may go away, and the next person takes what it reads.
///
/// Scenario: a stand-in changes its key and gives a token of the new one; whoever exchanges the first code goes away while the keys are read again, and the answer comes only as somebody else exchanges a code.
///
/// Expected behavior:
/// - the second person's token gives its claims;
/// - the keys were read twice in all.
#[tokio::test]
async fn a_reading_outlasts_whoever_began_it() {
    let (stand_in, gate, issuer) = holding(&Signer::new("one")).await;
    let second = Signer::new("two");
    stand_in.publishes(&[second.published()]);
    stand_in.gives(&second.token(&stand_in.claims()));

    let question = tokio::select! {
        told = exchange(&issuer) => panic!("{told:?}"),
        question = keys_asked(&gate) => question,
    };
    let ((), told) = tokio::join!(question.passes(), gate.open(exchange(&issuer)));

    assert!(told.is_ok(), "{told:?}");
    assert_eq!(stand_in.times(KEYS).await, 2);
}

/// Whoever waits for a reading waits no longer than their own ten seconds, and the reading has ten of its own.
///
/// Scenario: a stand-in changes its key, and gives a token of the new one nine seconds after it was asked; its keys come only once that person was told, as somebody else exchanges a code.
///
/// Expected behavior:
/// - the first person finds the issuer unreachable, ten seconds after they asked;
/// - the second person's token gives its claims;
/// - the keys were read twice in all.
#[tokio::test]
async fn whoever_waits_for_a_reading_waits_ten_seconds_in_all() {
    let (stand_in, gate, issuer) = holding(&Signer::new("one")).await;
    let second = Signer::new("two");
    stand_in.publishes(&[second.published()]);
    stand_in.gives(&second.token(&stand_in.claims()));
    let began = Instant::now();

    let (first, question) = tokio::join!(exchange(&issuer), async {
        let question = gate.asked().await;
        later(9).await;
        question.passes().await;
        let question = gate.asked().await;
        tokio::time::pause();
        question
    });
    let waited = began.elapsed().as_secs();
    tokio::time::resume();
    let ((), next) = tokio::join!(question.passes(), gate.open(exchange(&issuer)));

    assert_eq!(first, Err(Away::Unreachable.into()));
    assert_eq!(waited, 10);
    assert!(next.is_ok(), "{next:?}");
    assert_eq!(stand_in.times(KEYS).await, 2);
}

/// All who wait for a first reading are told by its end, and whoever comes after a failed one begins another.
///
/// Scenario: two browsers are to be sent to a stand-in whose description does not come, the second a second after the first; a third is once both are told, and then it comes.
///
/// Expected behavior:
/// - the first two find the issuer unreachable at the tenth second, so that the second put no question of its own, which would have had until the eleventh;
/// - the third is sent, by the one description that was given.
#[tokio::test]
async fn all_who_wait_for_a_reading_are_told_by_its_end() {
    let stand_in = StandIn::publishing(&[]).await;
    let gate = Gate::before(&stand_in).await;
    stand_in.describes(&gate, &["issuer"]);
    let issuer = stand_in::issuer(&gate.address());
    let asked = asked();
    let began = Instant::now();

    let (first, (second, held)) = tokio::join!(issuer.begin(&asked), async {
        let question = gate.asked().await;
        later(1).await;
        let second = issuer.begin(&asked);
        tokio::time::pause();
        (second.await, question)
    });
    let waited = began.elapsed().as_secs();
    tokio::time::resume();
    drop(held);
    let third = gate.open(issuer.begin(&asked)).await;

    assert_eq!(
        [first, second],
        [Err(Away::Unreachable), Err(Away::Unreachable)]
    );
    assert_eq!(waited, 10);
    assert!(third.is_ok(), "{third:?}");
    assert_eq!(stand_in.times(DESCRIPTION).await, 1);
}

/// Whoever's key is held waits for nobody's reading.
///
/// Scenario: a stand-in gives a token of a key that it does not publish, and its keys do not come; meanwhile it gives a token of the key that is held.
///
/// Expected behavior:
/// - the second token gives its claims while the first still waits;
/// - the first is refused as of an unknown key once the keys come.
#[tokio::test]
async fn whoever_needs_no_reading_waits_for_none() {
    let first = Signer::new("one");
    let (stand_in, gate, issuer) = holding(&first).await;
    stand_in.gives(&Signer::new("two").token(&stand_in.claims()));
    let waiting = exchange(&issuer);
    tokio::pin!(waiting);
    let question = tokio::select! {
        told = &mut waiting => panic!("{told:?}"),
        question = keys_asked(&gate) => question,
    };

    stand_in.gives(&first.token(&stand_in.claims()));
    let held = gate.open(exchange(&issuer)).await;
    let ((), unknown) = tokio::join!(question.passes(), waiting);

    assert!(held.is_ok(), "{held:?}");
    assert_eq!(unknown, Err(Untrusted::UnknownKey.into()));
}

/// Two who need the keys read again at one moment have them read once.
///
/// Scenario: a stand-in changes its key, and two codes are exchanged at once for tokens of the new one, both of which are given before the keys are.
///
/// Expected behavior:
/// - both tokens give their claims;
/// - the keys were read twice in all.
#[tokio::test]
async fn two_at_one_moment_have_one_reading() {
    let (stand_in, gate, issuer) = holding(&Signer::new("one")).await;
    let second = Signer::new("two");
    stand_in.publishes(&[second.published()]);
    stand_in.gives(&second.token(&stand_in.claims()));

    let both = Box::pin(async { tokio::join!(exchange(&issuer), exchange(&issuer)) });
    let (one, other) = gate.open(both).await;

    assert!(one.is_ok() && other.is_ok(), "{one:?} {other:?}");
    assert_eq!(stand_in.times(KEYS).await, 2);
}
