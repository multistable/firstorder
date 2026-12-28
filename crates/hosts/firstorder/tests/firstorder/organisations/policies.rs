// SPDX-License-Identifier: Apache-2.0
//! The policies that an organisation is made with: the default, and a folder's after it where `org create --policy` gives one; and a policy that another unit keeps under the same id as the organisation is being made.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use access_application::{Founders, NewOrganisation};
use access_infrastructure::bound;
use board_application::{MadeWhole, Making, keep_policy_files, make_organisation};
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use pg::TestDatabase;
use wire::access::GrantId;
use wire::board::ActorId;
use wire::policy::{self, default_policy};

use super::{ACME, ORG_CREATE, acme, answered, empty, listed, log, migrate};
use crate::policy::folder;

/// Returns the number and the files of the last policy that `board` keeps; none where it keeps none.
async fn last(board: &PostgresStore) -> Option<(u32, BTreeMap<String, String>)> {
    let (_, kept) = board.policy(board.begin().await.unwrap()).await.unwrap();
    kept.map(|kept| (kept.number.get().get(), kept.files))
}

/// Returns the text of each file of the folder at `path`, under its name.
fn files(path: &PathBuf) -> BTreeMap<String, String> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let text = fs::read_to_string(entry.path()).unwrap();
            (entry.file_name().into_string().unwrap(), text)
        })
        .collect()
}

/// Returns the making of `acme`, with the default policy alone.
fn making() -> Making {
    let grace: policy::Email = "grace@example.com".parse().unwrap();
    Making {
        organisation: acme(),
        new: NewOrganisation::new(&grace),
        ids: Founders {
            platform: ActorId::numbered(0xa0),
            first: ActorId::numbered(0xa1),
        },
        grant: GrantId::numbered(0xa2),
        policy: None,
        token: None,
    }
}

/// A folder's policy is kept with the organisation, after the default, which stays its number 1 and judges the two lines of the making.
///
/// Scenario: `org create acme` is run with a made-up policy's folder; the last policy is read, then taken out by hand, and the one before it is read.
///
/// Expected behavior:
/// - it exits 0; the last policy is the number 2, with the folder's files, and the one before it the number 1, with the default's;
/// - the log holds two lines, each judged under the policy 1.
#[tokio::test]
async fn a_folders_policy_follows_the_default_as_the_second() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "folder", &[]);
    let policy = folder("org create folder", "OPS", "grace@example.com");
    let board = PostgresStore::new(bound(test.database().clone(), &acme()));
    let given = ["--policy", policy.to_str().unwrap()];

    let (exit, made) = answered(&test, &[ACME.as_slice(), &given].concat(), ORG_CREATE);
    let second = last(&board).await;
    let lines = log(&test, &acme()).await;
    test.kept("DELETE FROM policies WHERE org = 'acme' AND number = 2")
        .await
        .unwrap();
    let first = last(&board).await;
    test.remove().await.unwrap();

    assert_eq!((migrated, exit), (Some(0), Some(0)), "{made}");
    assert_eq!(second, Some((2, files(&policy))));
    assert_eq!(first, Some((1, default_policy())));
    let judged: Vec<u32> = lines.iter().map(|line| line.policy.get().get()).collect();
    assert_eq!(judged, [1, 1]);
}

/// A folder that holds the default policy, text for text, keeps nothing more: the organisation stays at its policy 1.
///
/// Scenario: `org create acme` is run with a folder that holds the default policy's own files.
///
/// Expected behavior:
/// - it exits 0, and the last policy is the number 1, with the default's files;
/// - the log holds the two lines of the making alone.
#[tokio::test]
async fn a_folder_that_holds_the_default_policy_keeps_nothing_more() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "default", &[]);
    let policy = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("firstorder-default-policy");
    fs::create_dir_all(&policy).unwrap();
    for (name, text) in default_policy() {
        fs::write(policy.join(name), text).unwrap();
    }
    let given = ["--policy", policy.to_str().unwrap()];

    let (exit, made) = answered(&test, &[ACME.as_slice(), &given].concat(), ORG_CREATE);
    let kept = last(&PostgresStore::new(bound(test.database().clone(), &acme()))).await;
    let kinds: Vec<String> = log(&test, &acme())
        .await
        .iter()
        .map(|line| line.event.kind().to_owned())
        .collect();
    test.remove().await.unwrap();

    assert_eq!((migrated, exit), (Some(0), Some(0)), "{made}");
    assert_eq!(kept, Some((1, default_policy())));
    assert_eq!(kinds, ["org.created", "grant.given"]);
}

/// Of a policy that is being kept under an id and a making of its organisation that comes second, the making waits, finds the policy, and is refused with nothing written.
///
/// Scenario: a unit keeps a made-up policy under `acme` and is not finished; the making of `acme` begins beside it, and once it waits for a lock, the first unit is finished.
///
/// Expected behavior:
/// - a session came to wait, and the making answers that the id holds a policy;
/// - the policy kept is the number 1, the made-up one; the log is empty, and `org list` lists nothing.
#[tokio::test]
async fn a_policy_that_is_being_kept_first_refuses_the_making() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "policy first", &[]);
    let texts = files(&folder("kept first", "OPS", "grace@example.com"));
    let organisation = bound(test.database().clone(), &acme());
    let board = PostgresStore::new(organisation.clone());
    let access = access_infrastructure::PostgresStore::new(organisation);
    let keeping = board
        .lock_policy(board.begin().await.unwrap())
        .await
        .unwrap();
    let (keeping, _) = board.keep_policy(keeping, &texts).await.unwrap();

    let begun = access_infrastructure::begin(test.database()).await.unwrap();
    let making = making();
    let (made, waited) = tokio::join!(
        Box::pin(make_organisation(&board, &access, begun, &making)),
        finished_once_waited_for(&test, &board, keeping)
    );
    let (_, became) = became(made.unwrap());
    let kept = last(&board).await;
    let lines = log(&test, &acme()).await;
    let organisations = listed(&test);
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    assert!(waited, "the making did not wait for the policy's keeping");
    assert_eq!(became, "refused for the policy kept");
    assert_eq!(kept, Some((1, texts)));
    assert_eq!((lines, organisations), (Vec::new(), Vec::new()));
}

/// Of a making of an organisation and a policy kept under its id that comes second, the policy waits, and follows the making's own.
///
/// Scenario: the making of `acme` writes all of it but the engine's place, and its unit is not finished; a made-up policy is kept under `acme` beside it, and once it waits for a lock, the making's unit is finished.
///
/// Expected behavior:
/// - a session came to wait, and the policy is kept as the number 2, which is the last, with its files;
/// - `org list` lists `acme`, and its log holds its two lines.
#[tokio::test]
async fn a_policy_kept_while_an_organisation_is_made_follows_its_own() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "making first", &[]);
    let texts = files(&folder("kept second", "OPS", "grace@example.com"));
    let organisation = bound(test.database().clone(), &acme());
    let board = PostgresStore::new(organisation.clone());
    let access = access_infrastructure::PostgresStore::new(organisation);
    let begun = access_infrastructure::begin(test.database()).await.unwrap();
    let made = make_organisation(&board, &access, begun, &making()).await;
    let (made, became) = became(made.unwrap());
    assert_eq!(became, "made");
    let (unit, _) = made.unwrap();

    let (number, waited) = tokio::join!(
        Box::pin(keep_policy_files(&board, &texts)),
        finished_once_waited_for(&test, &board, unit)
    );
    let kept = last(&board).await;
    let lines = log(&test, &acme()).await;
    let organisations = listed(&test);
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    assert!(waited, "the policy's keeping did not wait for the making");
    assert_eq!(number.map(|number| number.get().get()), Ok(2));
    assert_eq!(kept, Some((2, texts)));
    assert_eq!(organisations, [("acme".to_owned(), false)]);
    assert_eq!(lines.len(), 2, "{lines:?}");
}

/// Returns what `made` holds, where the organisation was made, and what became of the making, in words.
fn became<T>(made: MadeWhole<T>) -> (Option<T>, &'static str) {
    match made {
        MadeWhole::New(made) => (Some(made), "made"),
        MadeWhole::Kept => (None, "refused for the organisation kept"),
        MadeWhole::Removed => (None, "refused for the organisation removed"),
        MadeWhole::PolicyKept => (None, "refused for the policy kept"),
    }
}

/// Finishes `unit` of `board` once a session of `test` waits for a lock, or once none came to, and returns whether one did.
async fn finished_once_waited_for(
    test: &TestDatabase,
    board: &PostgresStore,
    unit: pg::Transaction,
) -> bool {
    let waiter = test.waiter().await.unwrap();
    board.finish(unit).await.unwrap();
    waiter.is_some()
}
