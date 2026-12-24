// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program twice on one test database: it makes the one organisation that it serves as it starts, once, with the policy's owner named first in it.

use std::fs;
use std::slice;
use std::str::FromStr;

use access_application::{Made, NewOrganisation, Store, make_organisation};
use access_domain::Email;
use pg::TestDatabase;
use wire::board::ActorId;
use wire::policy;

use super::{LOOPBACK, VARIABLE, asked, fresh, local, on, serve, started, stopped};
use crate::policy::folder;

/// The id of the one organisation that the program serves.
const LOCAL: &str = "local";

/// Returns the actor's id numbered `n`, which no run draws.
fn actor(n: u8) -> ActorId {
    ActorId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}

/// Returns what access's act makes of the one organisation, asked with Grace named first and ids that no run drew: `Kept` where a run made it.
async fn made_again(test: &TestDatabase) -> Made {
    let store = access_infrastructure::PostgresStore::new(local(test));
    let grace = policy::Email::from_str("grace@example.com").unwrap();
    let new = NewOrganisation::new(LOCAL.parse().unwrap(), &grace);
    let unit = access_infrastructure::begin(test.database()).await.unwrap();
    make_organisation(&store, unit, &new, actor(98), actor(99))
        .await
        .unwrap()
}

/// Serves the policy in the folder `name`, whose owner is Grace, on `test` once, and stops it once ready; returns the status of its readiness and its exit.
fn served(test: &TestDatabase, name: &str) -> (u16, Option<i32>) {
    let policy = folder(name, "OPS", "grace@example.com");
    served_from(test, &policy)
}

/// Serves the policy in the folder `policy` on `test` once, and stops it once ready; returns the status of its readiness and its exit.
fn served_from(test: &TestDatabase, policy: &std::path::Path) -> (u16, Option<i32>) {
    let mut command = serve(&on(policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let ready = asked(listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    assert_eq!(exit, Some(0), "{answer}");
    (ready, exit)
}

/// `serve` started twice on one database makes the one organisation that it serves once: the first start makes it, with the policy's owner named first in it, and the second finds it kept, and serves.
///
/// Scenario: the program serves a made-up policy whose owner is `grace@example.com` on an empty test database, and is stopped once ready; access's act is then asked to make the organisation `local`; the program serves again, and the act is asked again.
///
/// Expected behavior:
/// - both runs are ready and exit 0;
/// - after each, the act finds `local` kept, and writes nothing;
/// - access keeps an actor for Grace's address that the act did not give.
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
    test.remove().await.unwrap();

    assert_eq!([first, second], [(200, Some(0)); 2]);
    assert_eq!([after_first, after_second], [Made::Kept; 2]);
    let kept = actors.get(&grace).copied();
    assert!(kept.is_some_and(|kept| kept != actor(99)), "{actors:?}");
}

/// `serve` on a policy that names no owner makes no organisation, since one is made with the person named first in it, and serves.
///
/// Scenario: the made-up policy's folder, with people who list nobody and one tag that names no one, is served on an empty test database, and stopped once ready; access's act is then asked to make the organisation `local`.
///
/// Expected behavior:
/// - the run is ready and exits 0;
/// - the act makes `local`, which the run did not, with Grace as the actor that it gave.
#[tokio::test]
async fn serve_on_a_policy_with_no_owner_makes_no_organisation() {
    let test = fresh().await;
    let policy = folder("served no owner", "OPS", "grace@example.com");
    fs::write(
        policy.join("people.toml"),
        "person = []\n\n[working]\ndays = [\"monday\"]\nzone = \"Europe/London\"\n\n[reminders]\nunseen_after_hours = 24\n",
    )
    .unwrap();
    fs::write(
        policy.join("tags.toml"),
        "[tag.paused]\nmeans = \"Paused.\"\nhold = { what = \"turns\" }\n",
    )
    .unwrap();

    let run = served_from(&test, &policy);
    let after = made_again(&test).await;
    test.remove().await.unwrap();

    assert_eq!(run, (200, Some(0)));
    assert!(
        matches!(after, Made::New { platform: _, first } if first == actor(99)),
        "{after:?}"
    );
}
