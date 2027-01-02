// SPDX-License-Identifier: Apache-2.0
//! Who calls, told to the caller alone, by a browser's sign-in as by a token: what is told of each sort of caller, whom the policy is asked for, and that nobody is told anything by a credential that signs nobody in. The policy is one that a test answers for, and the credentials are the store's own.

use std::future::ready;
use std::sync::Mutex;

use access_infrastructure::testing::Empty;
use access_ports::suite::{
    LONG_AGO, Stores as _, address_of, bound, identity, keep_automations_token, keep_persons_token,
    keep_pools_token,
};
use access_ports::{CallerFacts, Callers as _};
use firstorder_access_application::{
    Called, Email, Failure, Names, NoBearer, NoSignIn, SignInSecret, Token, TokenEnding, TokenType,
    caller_by_sign_in, caller_by_token,
};
use wire::access::{CallerSort, CallerView, CallersOrganisation};

use super::signs_in_from_a_browser;
use crate::given::{actor, elsewhere, organisation, ours, time, token};
use crate::people::{NOBODY, people};

/// A policy in force: what it calls its organisation and whoever is asked for, and each address that it was asked for.
struct Policy {
    called: Called,
    asked: Mutex<Vec<Option<Email>>>,
}

impl Policy {
    /// Returns a policy that nobody has asked yet, which calls them `called`.
    fn calling(called: Called) -> Self {
        Self {
            called,
            asked: Mutex::default(),
        }
    }

    /// Returns each address that it was asked for, in turn; none where it was asked for nobody.
    fn asked(&self) -> Vec<Option<Email>> {
        self.asked.lock().unwrap().clone()
    }
}

impl Names for Policy {
    fn called(
        &self,
        person: Option<&Email>,
    ) -> impl Future<Output = Result<Called, Failure>> + Send {
        self.asked.lock().unwrap().push(person.cloned());
        ready(Ok(self.called.clone()))
    }
}

/// Returns the automation's token of the tests' organisation, whose 32 bytes are each `n`.
fn automations(n: u8) -> Token {
    Token::made(TokenType::Automation, &ours(), &[n; 32])
}

/// Returns the address of the actor numbered `n`, in the type by which it is published.
fn published(n: u8) -> wire::policy::Email {
    address_of(actor(n)).as_str().parse().unwrap()
}

/// Each sort of caller is told of themselves alone, and the policy is asked for the address that is their own, and for nobody where they have none.
///
/// Scenario: a member is signed in from a browser; a laptop's token is kept for another; and an automation has a token. The policy calls the organisation Test Works, in the zone Europe/London, and whoever it is asked for Fay. Each asks who they are.
///
/// Expected behavior:
/// - each is told the organisation, by its id, its name and its zone; their sort, `page`, `laptop` and `automation`; their own actor; the name that the policy gave; their own address, and none for the automation; and the end that the store gives of their credential;
/// - the policy was asked for the first's address, for the second's, and for nobody.
#[tokio::test]
async fn each_caller_is_told_of_themselves_and_the_policy_is_asked_for_them_alone() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let secret = signs_in_from_a_browser(&empty, NOBODY, "nobody", 1).await;
    empty.automation_in(&ours(), actor(9)).await;
    let (laptop, automation) = (token(2), automations(9));
    let unit = empty.begin_now(&ours()).await.unwrap();
    let kept = keep_persons_token(&store, unit, &address_of(actor(2)), actor(2), &laptop).await;
    let kept = keep_automations_token(&store, kept.unwrap(), actor(9), &automation).await;
    empty.finish(kept.unwrap()).await;
    let policy = Policy::calling(Called {
        organisation: Some("Test Works".to_owned()),
        zone: Some("Europe/London".to_owned()),
        person: Some("Fay".to_owned()),
    });

    let page = caller_by_sign_in(&store, &policy, &ours(), &secret).await;
    let mut told = vec![page.unwrap().unwrap()];
    let mut facts = vec![store.of_sign_in(secret.digest()).await.unwrap().unwrap()];
    for shown in [&laptop, &automation] {
        let caller = caller_by_token(&store, &policy, shown).await;
        told.push(caller.unwrap().unwrap());
        facts.push(store.of_token(&shown.hash()).await.unwrap().unwrap());
    }
    empty.remove().await.unwrap();

    let organisation = CallersOrganisation {
        id: ours(),
        name: Some("Test Works".to_owned()),
        zone: "Europe/London".to_owned(),
    };
    let each = [
        (CallerSort::Page, NOBODY, Some(published(NOBODY))),
        (CallerSort::Laptop, 2, Some(published(2))),
        (CallerSort::Automation, 9, None),
    ];
    let expected: Vec<CallerView> = each
        .into_iter()
        .zip(&facts)
        .map(|((sort, n, address), facts)| CallerView {
            organisation: organisation.clone(),
            sort: sort.into(),
            actor: actor(n),
            name: Some("Fay".to_owned()),
            address,
            ends: facts.ends,
        })
        .collect();
    assert_eq!(told, expected);
    let asked = [Some(address_of(actor(NOBODY))), Some(address_of(actor(2)))];
    assert_eq!(policy.asked(), [asked.as_slice(), &[None]].concat());
}

/// What a policy does not write is told as this: an organisation with no name has none, one with no zone goes by the program's, and a guest, whom the policy does not list, has no name and is told their own address still.
///
/// Scenario: the policy writes neither a name nor a zone, and does not list the person whose laptop's token is kept; the laptop asks who it is.
///
/// Expected behavior:
/// - the caller has no name and their own address, and the organisation no name and the zone `UTC`.
#[tokio::test]
async fn a_guest_has_no_name_and_an_organisation_that_writes_nothing_goes_by_utc() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let kept = keep_persons_token(&store, unit, &address_of(actor(7)), actor(7), &token(7)).await;
    empty.finish(kept.unwrap()).await;
    let policy = Policy::calling(Called {
        organisation: None,
        zone: None,
        person: None,
    });

    let told = caller_by_token(&store, &policy, &token(7)).await;
    empty.remove().await.unwrap();

    let told = told.unwrap().unwrap();
    let (organisation, zone) = (told.organisation.name, told.organisation.zone);
    assert_eq!((organisation, zone.as_str()), (None, "UTC"));
    assert_eq!((told.name, told.address), (None, Some(published(7))));
}

/// Returns why each of `shown` signs nobody in, by the use case of a token on the store of `empty`, with `policy` in force.
async fn refused_by_token(empty: &Empty, policy: &Policy, shown: &[&Token]) -> Vec<NoBearer> {
    let mut refused = Vec::new();
    for token in shown {
        let told = caller_by_token(&empty.store_of(&ours()), policy, token).await;
        refused.push(told.unwrap().unwrap_err());
    }
    refused
}

/// A credential that signs nobody in tells nothing, though the store keeps it, and the policy is not asked.
///
/// Scenario: a laptop's token of 1 January 2001 has ended; a pool's is live; each is shown, and so are a laptop's that nothing keeps, and one of another organisation; then a browser shows the secret of no sign-in, and one that is live, as a sign-in of another organisation.
///
/// Expected behavior:
/// - the tokens are refused as `Ended`, `Unknown`, `Unknown` and `Elsewhere`, though the store has an address or an end to tell of the first;
/// - the browser's are `Gone` and `Elsewhere`;
/// - the policy was asked for nobody.
#[tokio::test]
async fn a_credential_that_signs_nobody_in_tells_nothing() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    let pool = Token::made(TokenType::Pool, &ours(), &[4; 32]);
    let unit = empty.begin_at(&ours(), LONG_AGO).await.unwrap();
    let kept = keep_persons_token(&store, unit, &address_of(actor(2)), actor(2), &token(2)).await;
    empty.finish(kept.unwrap()).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let kept = keep_pools_token(&store, unit, &"main".parse().unwrap(), &pool).await;
    empty.finish(kept.unwrap()).await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let live = signs_in_from_a_browser(&empty, NOBODY, "nobody", 1).await;
    let policy = Policy::calling(Called {
        organisation: Some("Test Works".to_owned()),
        zone: None,
        person: Some("Fay".to_owned()),
    });

    let shown = [&token(2), &pool, &token(3), &elsewhere(2)];
    let by_token = refused_by_token(&empty, &policy, &shown).await;
    let (none, beta) = (
        SignInSecret::read(&"s".repeat(43)).unwrap(),
        organisation("beta"),
    );
    let gone = caller_by_sign_in(&store, &policy, &ours(), &none).await;
    let abroad = caller_by_sign_in(&store, &policy, &beta, &live).await;
    let ended: Option<CallerFacts> = store.of_token(&token(2).hash()).await.unwrap();
    empty.remove().await.unwrap();

    let (unknown, elsewhere) = (NoBearer::Unknown, NoBearer::Elsewhere);
    let ran_out = NoBearer::Ended(TokenEnding::RanOut(time("2001-01-31T00:00:00Z")));
    assert_eq!(by_token, [ran_out, unknown, unknown, elsewhere]);
    assert_eq!(gone, Ok(Err(NoSignIn::Gone)));
    assert_eq!(abroad, Ok(Err(NoSignIn::Elsewhere)));
    assert_eq!(ended.unwrap().address, Some(published(2)));
    assert_eq!(policy.asked(), []);
}
