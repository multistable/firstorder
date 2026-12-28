// SPDX-License-Identifier: Apache-2.0
//! What `up` leaves in the credentials file of the user who runs it: a live token of its database, with its address, first in the file; when it keeps another, and when none; the port that it asks for again; and the files that it refuses. No line that it writes, on either stream, holds a token.

use std::fs;
use std::net::{SocketAddr, TcpListener};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use access_application::{Store as _, Token};
use access_domain::Email;
use access_ports::Found;
use cli::LOG_VARIABLE;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::board::ActorId;
use wire::{Credentials, CredentialsFile, policy};

use super::refused::refused;
use super::{Folder, SCHEMA, brought_up, empty};
use crate::calls::{kept_token, made_up, settings_of};
use crate::running::ended;
use crate::schema::admitted;
use crate::serve::{LOCAL, VARIABLE, local, signalled, started};
use crate::unreached::NOWHERE;

/// The statement that fails unless the database keeps one token.
pub(super) const ONE_TOKEN: &str = "DO $$ BEGIN
    IF (SELECT count(*) FROM tokens) <> 1 THEN
        RAISE EXCEPTION 'the database keeps another number of tokens than one';
    END IF;
END $$";

/// The statement that fails unless the database keeps no token.
const NO_TOKEN: &str = "DO $$ BEGIN
    IF EXISTS (SELECT FROM tokens) THEN
        RAISE EXCEPTION 'the database keeps a token';
    END IF;
END $$";

/// Returns what the credentials file of `folder`'s user holds.
fn held(folder: &Folder) -> CredentialsFile {
    toml::from_str(&fs::read_to_string(folder.credentials()).unwrap()).unwrap()
}

/// Writes `text` as the credentials file of `folder`'s user, with the permissions of `mode`.
fn written(folder: &Folder, text: &str, mode: u32) {
    let file = folder.credentials();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, text).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
}

/// Returns what `test` finds of the token of `credentials`, in the organisation `local`.
async fn found(test: &TestDatabase, credentials: &Credentials) -> Found {
    let token = Token::read(&credentials.token).unwrap();
    access_infrastructure::PostgresStore::new(local(test))
        .token(&token.hash())
        .await
        .unwrap()
}

/// Returns the actor of `ada@localhost` in the organisation `local` of `test`.
async fn ada(test: &TestDatabase) -> ActorId {
    let ada = Email::read(&"ada@localhost".parse::<policy::Email>().unwrap());
    let access = access_infrastructure::PostgresStore::new(local(test));
    let actors = access.actors(std::slice::from_ref(&ada)).await.unwrap();
    actors[&ada]
}

/// Returns whether `found` is a live token of `actor`, of the type `laptop`.
fn live(found: Found, actor: ActorId) -> bool {
    found
        == Found::Live {
            actor,
            r#type: access_application::TokenType::Laptop,
        }
}

/// Returns the address of the server that `credentials` name.
fn address(credentials: &Credentials) -> SocketAddr {
    let address = credentials.url.strip_prefix("http://").unwrap();
    address.parse().unwrap()
}

/// The credentials file that `up` leaves is all that its user needs to call the server: the settings are read with what the file holds and nothing else, and no line of `up`'s holds the token.
///
/// Scenario: `ada`, who has no credentials file, runs `up` on an empty database, with every line of the program's log asked for; the organisation's settings are read by the address, the organisation and the token that the file holds; and `up` is stopped.
///
/// Expected behavior:
/// - the file is readable and writable by its user alone, and holds one server's credentials: the address that `up` said, and a laptop's token of `local`, which the store finds live, ada's;
/// - the settings are answered, 200;
/// - neither stream holds the token, nor the 49 characters after its organisation; standard output holds the two lines, where it listens and its answer.
#[tokio::test]
async fn the_credential_alone_reads_the_settings() {
    let test = empty().await;
    let folder = Folder::repository("credential");
    let mut command = folder.up("ada");
    command.env(LOG_VARIABLE, "trace");
    test.hand_to(&mut command, VARIABLE);

    let (running, listen) = started(&mut command);
    let mode = fs::metadata(folder.credentials()).unwrap().permissions();
    let file = held(&folder);
    let organisation = wire::organisation_of(&file.first.token).unwrap();
    let (status, _) = settings_of(
        organisation.as_str(),
        address(&file.first),
        &file.first.token,
    );
    signalled(&running, "TERM");
    let output = running.output();
    let kept = live(found(&test, &file.first).await, ada(&test).await);
    test.remove().await.unwrap();

    assert_eq!(mode.mode() & 0o777, 0o600);
    assert_eq!(address(&file.first), listen);
    assert!(file.others.is_empty(), "{file:?}");
    assert!(file.first.token.starts_with("fo_laptop_local_"));
    assert!(kept, "the token is live, ada's");
    assert_eq!(status, 200);
    let (said, errors) = (
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    let secret = file.first.token.strip_prefix("fo_laptop_local_").unwrap();
    assert!(!said.contains(secret), "standard output holds the token");
    assert!(!errors.contains(secret), "standard error holds the token");
    assert_eq!(said.lines().count(), 2, "{said}");
}

/// The credentials of the other servers stay in the file as they were, after the ones that `up` leaves there.
///
/// Scenario: `ada`'s credentials file holds a made-up server's credentials of `acme` and, among the others, another's of `local`, whose tokens the database does not know; and she runs `up` on an empty database.
///
/// Expected behavior:
/// - the file holds the address that `up` said first, with another token than the two;
/// - the two are after it, each as it was, in their order.
#[tokio::test]
async fn another_addresss_credential_stays() {
    let test = empty().await;
    let folder = Folder::repository("others");
    let other = |port: u16, org: &str| Credentials {
        url: format!("http://127.0.0.1:{port}"),
        token: made_up(org),
    };
    let before = CredentialsFile {
        first: other(1, "acme"),
        others: vec![other(2, LOCAL)],
    };
    written(&folder, &toml::to_string(&before).unwrap(), 0o600);

    let (said, ready, _) = brought_up(&test, &folder, "ada");
    let after = held(&folder);
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    assert_eq!(
        json!(address(&after.first).to_string()),
        said["address"],
        "{after:?}"
    );
    let two = [other(1, "acme"), other(2, LOCAL)];
    assert!(two.iter().all(|other| other.token != after.first.token));
    assert!(after.others == two, "{after:?}");
}

/// Another person's live token of the same database is no credential of the one who runs `up`: they are given their own, and that one stays among the others.
///
/// Scenario: `ada` runs `up` on an empty database; her credentials file is written again with a live token of `alan@example.com`'s of the same organisation; and she runs `up` again.
///
/// Expected behavior:
/// - the file holds a live token of ada's first;
/// - alan's credentials are the only others, as they were.
#[tokio::test]
async fn another_persons_token_is_not_taken_for_ones_own() {
    let test = empty().await;
    let folder = Folder::repository("persons");

    brought_up(&test, &folder, "ada");
    let alan = Credentials {
        url: "http://127.0.0.1:1".to_owned(),
        token: kept_token(&local(&test), LOCAL, "alan@example.com").await,
    };
    written(&folder, &toml::to_string(&alan).unwrap(), 0o600);
    brought_up(&test, &folder, "ada");
    let after = held(&folder);
    let kept = live(found(&test, &after.first).await, ada(&test).await);
    test.remove().await.unwrap();

    assert!(kept, "the token is live, ada's");
    assert!(after.others == [alan], "{after:?}");
}

/// A token that ended is replaced in the file by one that is live, at the same address.
///
/// Scenario: `ada` runs `up` on an empty database; her token is made to have ended, by hand; and she runs `up` again.
///
/// Expected behavior:
/// - the file holds another token, live, ada's, and not the one that ended, whether first or among the others;
/// - its address is the first run's.
#[tokio::test]
async fn a_token_that_ended_is_replaced() {
    let test = empty().await;
    let folder = Folder::repository("ended");

    brought_up(&test, &folder, "ada");
    let before = held(&folder);
    test.kept(
        "UPDATE tokens SET made = made - interval '31 days', ends = now() - interval '1 second'",
    )
    .await
    .unwrap();
    let ended = found(&test, &before.first).await;
    brought_up(&test, &folder, "ada");
    let after = held(&folder);
    let kept = live(found(&test, &after.first).await, ada(&test).await);
    test.remove().await.unwrap();

    assert_eq!(ended, Found::Ended);
    assert!(
        after.first.token != before.first.token,
        "the token is another"
    );
    assert!(kept, "the token is live, ada's");
    assert_eq!(after.first.url, before.first.url);
    assert!(after.others.is_empty(), "{after:?}");
}

/// A port that another program holds gives another, and the file then names that one, with the token that it held.
///
/// Scenario: `ada` runs `up` on an empty database and stops it; the test listens at the port that it had; and she runs `up` again.
///
/// Expected behavior:
/// - the second run is ready, at another address;
/// - the file holds that address, the first run's token and nothing of others, and the database keeps that one token.
#[tokio::test]
async fn a_port_that_is_taken_gives_another() {
    let test = empty().await;
    let folder = Folder::repository("taken");

    brought_up(&test, &folder, "ada");
    let before = held(&folder);
    let taken = TcpListener::bind(address(&before.first)).unwrap();
    let (said, ready, _) = brought_up(&test, &folder, "ada");
    drop(taken);
    let after = held(&folder);
    let one = test.kept(ONE_TOKEN).await;
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    assert_ne!(after.first.url, before.first.url);
    assert_eq!(json!(address(&after.first).to_string()), said["address"]);
    assert!(
        after.first.token == before.first.token,
        "the token is the first run's"
    );
    assert!(after.others.is_empty(), "{after:?}");
    assert_eq!(one, Ok(()));
}

/// A person whose token is live and whose credentials file is gone is given another token, and the earlier one is left to its end.
///
/// Scenario: `ada` runs `up` on an empty database, her credentials file is removed, and she runs `up` again.
///
/// Expected behavior:
/// - the file holds another token than the first run's;
/// - both are live, ada's.
#[tokio::test]
async fn a_file_that_is_gone_is_given_another_token() {
    let test = empty().await;
    let folder = Folder::repository("gone");

    brought_up(&test, &folder, "ada");
    let before = held(&folder);
    fs::remove_file(folder.credentials()).unwrap();
    brought_up(&test, &folder, "ada");
    let after = held(&folder);
    let ada = ada(&test).await;
    let kept = [
        live(found(&test, &before.first).await, ada),
        live(found(&test, &after.first).await, ada),
    ];
    test.remove().await.unwrap();

    assert!(
        after.first.token != before.first.token,
        "the token is another"
    );
    assert_eq!(kept, [true, true]);
}

/// A credentials file that `up` cannot use is refused before the database is opened, by what is wrong with it, and nothing that it holds is said.
///
/// Scenario: `up` is run on a database that no server answers: with no `HOME`; with a file that its group may read; with a file that holds a marked word and is no credentials file; and with a folder in the file's place.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with one next step: to set `HOME`, to let the owner alone read and write the file, and, for the last two, to move it away;
/// - the details of the last three give the file's path;
/// - no answer holds the token or the marked word.
#[test]
fn a_file_that_up_cannot_use_is_refused_before_anything_is_made() {
    let folder = Folder::repository("unusable");
    let file = folder.credentials();
    let shown = file.display().to_string();
    let run = |home: bool| {
        let mut command = folder.up("ada");
        command.env(VARIABLE, NOWHERE);
        if !home {
            command.env_remove("HOME");
        }
        ended(&mut command)
    };
    let token = made_up(LOCAL);

    let homeless = run(false);
    let credentials = format!("url = \"http://127.0.0.1:1\"\ntoken = \"{token}\"\n");
    written(&folder, &credentials, 0o640);
    let open = run(true);
    written(&folder, "url = \"Tapirwords\n", 0o600);
    let other = run(true);
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    let unread = run(true);

    let at = json!({ "path": shown });
    let chmod = format!("Let its owner alone read and write it, as `chmod 600 {shown}`.");
    for ((exit, answer), details, fix) in [
        (homeless, Value::Null, "Set `HOME` to your own folder."),
        (open, at.clone(), &chmod),
        (other, at.clone(), "Move it away, and run `up` again."),
        (unread, at, "Move it away, and run `up` again."),
    ] {
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
        assert_eq!(answer["error"]["details"], details, "{answer}");
        assert_eq!(answer["fix"], fix);
        let said = answer.to_string();
        assert!(!said.contains(&token) && !said.contains("Tapirwords"));
    }
}

/// A credentials file that cannot be written is refused, stays as it was, and no token is kept.
///
/// Scenario: `ada`'s credentials file holds a made-up server's credentials, and a folder stands where the next file is written before it takes the file's name; she runs `up` on an empty database.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with the file's path, and a fix that says to make its folder one that she may write in;
/// - the file is as it was, and the answer holds nothing of its token;
/// - the database keeps no token.
#[tokio::test]
async fn a_file_that_cannot_be_written_is_refused_and_no_token_is_kept() {
    let test = empty().await;
    let folder = Folder::repository("unwritten");
    let token = made_up("acme");
    let before = format!("url = \"http://127.0.0.1:1\"\ntoken = \"{token}\"\n");
    written(&folder, &before, 0o600);
    let file = folder.credentials();
    fs::create_dir(Path::new(&file).with_extension("toml.part")).unwrap();

    let (exit, answer) = refused(&test, &folder, "ada");
    let left = fs::read_to_string(&file).unwrap();
    let none = test.kept(NO_TOKEN).await;
    test.remove().await.unwrap();

    assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
    assert_eq!(
        answer["error"]["details"],
        json!({ "path": file.display().to_string() })
    );
    assert_eq!(
        answer["fix"],
        "Make its folder one that this user may read and write in, and run `up` again."
    );
    assert!(!answer.to_string().contains("fo_laptop_"));
    assert!(left == before, "the file is as it was");
    assert_eq!(none, Ok(()));
}
