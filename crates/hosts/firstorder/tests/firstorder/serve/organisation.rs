// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program twice on one test database: it makes one organisation as it starts, once, with the policy's owner named first in it.

use std::fs;
use std::path::{Path, PathBuf};
use std::slice;
use std::str::FromStr;

use access_application::{Founders, Made, NewOrganisation, Store, make_organisation};
use access_domain::Email;
use pg::TestDatabase;
use wire::board::ActorId;
use wire::policy;

use super::{LOCAL, LOOPBACK, VARIABLE, asked, fresh, local, on, serve, started, stopped};
use crate::organisations::log;
use crate::policy::folder;

/// Returns the actor's id numbered `n`, which no run draws.
fn actor(n: u8) -> ActorId {
    ActorId::numbered(n.into())
}

/// Returns what access's act makes of the organisation that `serve` makes as it starts, asked with Grace named first and ids that no run drew, in a unit that is dropped: `Kept` where a run made it, else the first member's actor.
async fn made_again(test: &TestDatabase) -> Made<ActorId> {
    let store = access_infrastructure::PostgresStore::new(local(test));
    let grace = policy::Email::from_str("grace@example.com").unwrap();
    let new = NewOrganisation::new(&grace);
    let unit = access_infrastructure::begin(test.database()).await.unwrap();
    let ids = Founders {
        platform: actor(98),
        first: actor(99),
    };
    match make_organisation(&store, unit, &new, ids).await.unwrap() {
        Made::New((_, founders)) => Made::New(founders.first),
        Made::Kept => Made::Kept,
        Made::Removed => Made::Removed,
    }
}

/// Serves the policy in the folder `name`, whose owner is Grace, on `test` once, and stops it once ready; returns the status of its readiness and its exit.
fn served(test: &TestDatabase, name: &str) -> (u16, Option<i32>) {
    let policy = folder(name, "OPS", "grace@example.com");
    served_from(test, &policy)
}

/// Returns the folder `name` of a policy that names no owner: the made-up policy's, with people who list nobody and the two tags that every policy declares, which name no one.
pub(crate) fn unowned(name: &str) -> PathBuf {
    let policy = folder(name, "OPS", "grace@example.com");
    fs::write(policy.join("people.toml"), "person = []\n").unwrap();
    fs::write(
        policy.join("tags.toml"),
        "[tag.paused]\nmeans = \"Paused.\"\nhold = { what = \"turns\" }\n\n[tag.quarantined]\nmeans = \"Quarantined.\"\nhold = { what = \"turns\" }\n",
    )
    .unwrap();
    policy
}

/// Serves the policy in the folder `policy` on `test` once, and stops it once ready; returns the status of its readiness and its exit.
pub(crate) fn served_from(test: &TestDatabase, policy: &Path) -> (u16, Option<i32>) {
    let mut command = serve(&on(policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let ready = asked(listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    assert_eq!(exit, Some(0), "{answer}");
    (ready, exit)
}

/// `serve` started twice on one database makes the organisation that it makes as it starts once: the first start makes it, with the policy's owner named first in it, and the second finds it kept, and serves. Neither writes a line of its log, or gives its first owner a grant.
///
/// Scenario: the program serves a made-up policy whose owner is `grace@example.com` on an empty test database, and is stopped once ready; access's act is then asked to make the organisation `local`; the program serves again, and the act is asked again; last, the log of `local` and the grants of Grace's actor are read.
///
/// Expected behavior:
/// - both runs are ready and exit 0;
/// - after each, the act finds `local` kept, and writes nothing;
/// - access keeps an actor for Grace's address that the act did not give, and no grant of that actor's;
/// - the log of `local` holds no line.
#[tokio::test]
async fn serve_started_twice_makes_the_one_organisation_once() {
    let test = fresh().await;

    let first = served(&test, "served organisation");
    let after_first = made_again(&test).await;
    let second = served(&test, "served organisation again");
    let after_second = made_again(&test).await;
    let store = access_infrastructure::PostgresStore::new(local(&test));
    let grace = Email::read(&policy::Email::from_str("grace@example.com").unwrap());
    let actors = store.actors(slice::from_ref(&grace)).await.unwrap();
    let kept = actors[&grace];
    let unit = local(&test).begin().await.unwrap();
    let (_, grants) = store.grants(unit, kept).await.unwrap();
    let lines = log(&test, &LOCAL.parse().unwrap()).await;
    test.remove().await.unwrap();

    assert_eq!([first, second], [(200, Some(0)); 2]);
    assert_eq!([after_first, after_second], [Made::Kept; 2]);
    assert_ne!(kept, actor(99));
    assert!(grants.is_empty(), "{grants:?}");
    assert!(lines.is_empty(), "{lines:?}");
}

/// `serve` on a policy that names no owner makes no organisation, since one is made with the person named first in it, and serves.
///
/// Scenario: the made-up policy's folder, with people who list nobody and the two tags that every policy declares, which name no one, is served on an empty test database, and stopped once ready; access's act is then asked to make the organisation `local`.
///
/// Expected behavior:
/// - the run is ready and exits 0;
/// - the act makes `local`, which the run did not, with Grace as the actor that it gave.
#[tokio::test]
async fn serve_on_a_policy_with_no_owner_makes_no_organisation() {
    let test = fresh().await;
    let policy = unowned("served no owner");

    let run = served_from(&test, &policy);
    let after = made_again(&test).await;
    test.remove().await.unwrap();

    assert_eq!(run, (200, Some(0)));
    assert_eq!(after, Made::New(actor(99)));
}
