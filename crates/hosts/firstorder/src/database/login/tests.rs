// SPDX-License-Identifier: Apache-2.0
//! A login by a token, for a workload whose identity the test gives: what each token is signed with, and each refusal of one. No run of the built program shows them, since it finds its identity where it runs, and on a test's machine that is a person's own or none.

use std::io::ErrorKind;
use std::iter;
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use aws::{Credentials, NoCredentials, NoHost, Region, Unsigned};
use cli::DatabaseGiven;
use jiff::Timestamp;
use pg::{Address, BySocket, Failure, Met, TestAuthority, TestServer, Unopened};
use serde_json::{Value, json};
use tokio::time::{self, Instant};
use wire::Code;

use super::super::tests::{by_token, certified, handing, made_up, signing, token};
use super::super::{Identity, Opener};
use super::{Given, unasked};
use crate::refused::{parts, reason};

/// Where a database's server would stand that a test holds to be asked nothing.
struct Unasked {
    /// What takes no connection there.
    listener: TcpListener,
    /// The database there, at an address that checks its server, by a token.
    given: DatabaseGiven,
    /// The authority that the address names.
    _file: TestAuthority,
}

impl Unasked {
    /// Listens on a port of the loopback address that the system chooses.
    fn new() -> Self {
        let (file, _, _) = certified();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        Self {
            listener,
            given: by_token("keeper", port, "served", &file),
            _file: file,
        }
    }

    /// Returns a database at `address`, by a token too.
    fn at(&self, address: String) -> DatabaseGiven {
        DatabaseGiven {
            address,
            login: self.given.login,
        }
    }

    /// Asserts that `given` is refused to `serve` with `code`, as the database at `shown`, for `why` and with `fix`, by the opener that `change` makes of a test's, for a workload that is asked `asks` times and gives `answer`; and that the listener was asked nothing.
    async fn assert_refused(
        &self,
        (given, shown): (&DatabaseGiven, &str),
        (answer, asks): (Result<Credentials, NoCredentials>, usize),
        change: impl FnOnce(&mut Opener),
        (code, why, fix): (Code, &str, &str),
    ) {
        let (identity, asked) = handing([answer]);
        let mut opener = signing(identity);
        change(&mut opener);

        let refused = opener.open(given, "serve").await.err().unwrap();

        let (found, message, mend, details) = parts(&refused);
        assert_eq!(found, code, "{message}");
        assert_eq!(
            message,
            format!("The database at `{shown}` was not opened. {why}")
        );
        assert_eq!(mend, fix);
        assert_eq!(details, json!({ "database": shown }));
        assert_eq!(asked.len(), asks, "{message}");
        self.listener.set_nonblocking(true).unwrap();
        let connected = self.listener.accept().map(|(_, from)| from);
        assert_eq!(
            connected.unwrap_err().kind(),
            ErrorKind::WouldBlock,
            "{message}"
        );
    }
}

/// Each token is signed with the credentials that the workload has at that ask, and never with those of an ask before, so that credentials that end, or that are changed, do not end the login with them.
///
/// Scenario: a stand-in server over TLS asks each client for its password; a database there is opened by a token as `keeper`, for a workload that is given other credentials at its second ask, in an environment whose two variables name two regions; a transaction is begun and held; six minutes pass, on a clock that jumps; and another is begun, which takes a new connection.
///
/// Expected behavior:
/// - the first connection logged in by the token that the first credentials sign for the address's host, port and user, for the region that `AWS_REGION` names and at the program's time, and the second by the token that the second sign for the same;
/// - the workload was asked twice, each time for that region.
#[tokio::test]
async fn each_token_is_signed_with_the_credentials_that_the_workload_has_then() {
    let (file, certificate, key) = certified();
    let proof = format!("{}{}", certificate.pem(), key.serialize_pem());
    let mut server = TestServer::asking(&proof).await.unwrap();
    let (identity, mut asked) = handing([Ok(made_up(1)), Ok(made_up(2))]);
    let given = by_token("keeper", server.port(), "served", &file);

    let opened = signing(identity).open(&given, "serve").await;
    let (_, database) = opened.ok().unwrap();
    let before = database.begin().await.unwrap();
    time::pause();
    time::sleep(Duration::from_mins(6)).await;
    time::resume();
    let after = database.begin().await.unwrap();
    let met = [server.met().await, server.met().await];
    drop((before, after));
    let regions: Vec<Region> = iter::from_fn(|| asked.try_recv().ok()).collect();

    let logged_in = |nth| Some(Met::LoggedIn(token("keeper", server.port(), nth)));
    assert_eq!(met, [logged_in(1), logged_in(2)]);
    let region = Region::read("eu-west-2").unwrap();
    assert_eq!(regions, [region.clone(), region]);
}

/// A login by a token in an environment that names no region is refused before anything is asked, with the variable to set, and never says what one holds.
///
/// Scenario: a login by a token is asked for where neither variable names a region, one of them empty; and where `AWS_REGION` holds `EU/West`, and `AWS_DEFAULT_REGION` a region.
///
/// Expected behavior:
/// - each is refused `usage`, and its fix says to set `AWS_REGION`, and to run `serve` again;
/// - the first names both variables; the second names `AWS_REGION`, and not what it holds;
/// - neither the workload nor the server was asked anything.
#[tokio::test]
async fn an_environment_that_names_no_region_is_refused_before_anything_is_asked() {
    let server = Unasked::new();
    let checked = (&server.given, "db.example/served");
    let fix = "Set `AWS_REGION`, in the environment of the command, to the region of AWS that the database stands in, as `eu-west-2`. Then run `serve` again.";

    for (regions, why) in [
        (
            [None, Some("")],
            "A token is signed for the region that the database stands in, and neither `AWS_REGION` nor `AWS_DEFAULT_REGION` names one.",
        ),
        (
            [Some("EU/West"), Some("eu-west-2")],
            "`AWS_REGION` holds no region of AWS, as `eu-west-2` is one.",
        ),
    ] {
        let regions = regions.map(|region| region.map(Into::into));
        let change = |opener: &mut Opener| opener.regions = regions;
        let refusal = (Code::Usage, why, fix);
        server
            .assert_refused(checked, (Ok(made_up(1)), 0), change, refusal)
            .await;
    }
}

/// A login by a token to an address that no token can be signed for, or that checks no server, is refused before anything is asked, with what to change in the address.
///
/// Scenario: a login by a token is asked for at an address by a socket's folder, at one of the host `db.1`, which is neither a name nor an address in numbers, and at one that asks for `sslmode=prefer` and names no authority.
///
/// Expected behavior:
/// - each is refused `usage`, for the sentence of the crate that read it, and its fix says what the address is to hold, and to run `serve` again;
/// - neither the workload nor the server was asked anything.
#[tokio::test]
async fn an_address_that_no_token_serves_is_refused_before_anything_is_asked() {
    let server = Unasked::new();
    let checked = &server.given.address;
    let socket = "postgresql:///served?host=/firstorder-no-such-folder&user=keeper";
    let socket = server.at(socket.to_owned());
    let numbered = server.at(checked.replace("db.example", "db.1"));
    let (open, _) = checked.split_once("&sslmode=").unwrap();
    let unchecked = server.at(format!("{open}&sslmode=prefer"));

    for (at, why, fix) in [
        (
            (&socket, "/firstorder-no-such-folder/served"),
            BySocket.to_string(),
            BySocket.fix(),
        ),
        (
            (&numbered, "db.1/served"),
            NoHost.to_string(),
            "Name the server in the database's address by the name of its host.",
        ),
        (
            (&unchecked, "db.example/served"),
            Unopened::Unchecked.to_string(),
            "Give the address `sslmode=verify-full` and, as `sslrootcert`, the file of the certificate of the authority that signed the server's.",
        ),
    ] {
        let fix = format!("{fix} Then run `serve` again.");
        let refusal = (Code::Usage, why.as_str(), fix.as_str());
        server
            .assert_refused(at, (Ok(made_up(1)), 0), |_| (), refusal)
            .await;
    }
}

/// A workload that gives no credentials, and a login that cannot be signed, are refused before the server is asked; one with no identity as what the caller mends, and one whose identity did not give its credentials as what may pass.
///
/// Scenario: a login by a token is asked for by a workload with no identity, by one whose identity could not give its credentials, and at the last time that a timestamp holds, past which a token would end.
///
/// Expected behavior:
/// - the first and the last are refused `usage`, for the sentence of the crate that found it, with a fix that ends by saying to run `serve` again;
/// - the second is refused `away`, and its fix says first to run `serve` again;
/// - each workload was asked once, and the server nothing.
#[tokio::test]
async fn a_workload_that_gives_no_token_is_refused_before_the_server_is_asked() {
    let server = Unasked::new();
    let checked = (&server.given, "db.example/served");

    let missing = NoCredentials::Missing;
    let fix = "Run the command as a workload that the cloud gives an identity, as it does a pod whose service account has a role, or leave `--database-login` out to log in by a password. Then run `serve` again.";
    let refusal = (Code::Usage, &*missing.to_string(), fix);
    server
        .assert_refused(checked, (Err(missing), 1), |_| (), refusal)
        .await;

    let failed = NoCredentials::Failed;
    let fix = "Run `serve` again. Where it is refused so again, see that what gives the workload its credentials answers where the command runs, and that the workload may take the role that it is given.";
    let refusal = (Code::Away, &*failed.to_string(), fix);
    server
        .assert_refused(checked, (Err(failed), 1), |_| (), refusal)
        .await;

    let too_late = |opener: &mut Opener| opener.clock = || Timestamp::MAX;
    let fix = "See that the address's user is the name of a role of the database, and that this machine's clock is right. Then run `serve` again.";
    let refusal = (Code::Usage, &*Unsigned.to_string(), fix);
    server
        .assert_refused(checked, (Ok(made_up(1)), 1), too_late, refusal)
        .await;
}

/// A workload's identity that never answers.
struct Silent;

impl Identity for Silent {
    fn credentials<'a>(&'a self, _: &'a Region) -> Given<'a> {
        Box::pin(std::future::pending())
    }
}

/// An identity that does not answer holds a start for ten seconds and no longer, and is read as one that failed.
///
/// Scenario: a login by a token is asked for where the workload's identity never answers, on a clock that jumps.
///
/// Expected behavior:
/// - it is refused `away`, for the reason `no_credentials`, as credentials that were asked for and not given;
/// - ten seconds passed by the clock.
#[tokio::test(start_paused = true)]
async fn an_identity_that_does_not_answer_is_given_up_after_ten_seconds() {
    let server = Unasked::new();
    let (identity, _) = handing([]);
    let mut opener = signing(identity);
    opener.identity = Arc::new(Silent);

    let before = Instant::now();
    let refused = opener.open(&server.given, "serve").await.err().unwrap();
    let waited = before.elapsed();

    let (code, message, _, _) = parts(&refused);
    assert_eq!(code, Code::Away);
    assert_eq!(reason(&refused), "no_credentials");
    let why = NoCredentials::Failed.to_string();
    assert!(message.ends_with(&why), "{message}");
    let ten_seconds = Duration::from_secs(10)..Duration::from_secs(11);
    assert!(ten_seconds.contains(&waited), "{waited:?}");
}

/// A server that refuses a login by a token is told as one that was reached, with its code, and with what such a server asks of a login by a token, and never with a password to give; and a database that is not reached is told as it is for a login by a password.
///
/// Scenario: a database is not opened by a token since its server reported `28000`, and then since the connection went.
///
/// Expected behavior:
/// - the first is refused `usage`, with the server's code in the message and in the details, and a fix that names the membership, the right, the region, the clock and the database;
/// - the second is refused `away`.
#[test]
fn a_server_that_refuses_a_token_is_told_by_what_lets_one_in() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failed = |failure| parts(&unasked(Unopened::Failed(failure), &address, "serve"));

    let (code, message, fix, details) = failed(Failure::Reported {
        code: Some("28000".to_owned()),
        words: "the server's own words".to_owned(),
    });
    let (lost, _, _, of_lost): (_, _, _, Value) = failed(Failure::Lost);

    assert_eq!(code, Code::Usage);
    assert_eq!(
        message,
        "The database at `db.example/served` was not opened. Its server refused a login by a token, with `28000`."
    );
    assert_eq!(
        fix,
        "See that the server lets the address's user log in by a token, as a member of `rds_iam` does; that the workload's identity may connect as that user, by the right `rds-db:connect`; that the region that the environment names is the database's own; that this machine's clock is right; and that the server holds the database that the address names. Then run `serve` again."
    );
    assert_eq!(
        details,
        json!({"database": "db.example/served", "postgres_code": "28000"})
    );
    assert_eq!(lost, Code::Away);
    assert_eq!(of_lost, json!({"database": "db.example/served"}));
}
