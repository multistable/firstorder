// SPDX-License-Identifier: Apache-2.0
//! The organisation that `up` makes, as the stores that are built for it are bound to it; whether the environment gives a password; and what the program's own tests open a database with.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::future::ready;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use aws::{Credentials, Login, NoCredentials, Region, Token};
use cli::{Addresses as _, DatabaseGiven, DatabaseLogin};
use jiff::Timestamp;
use pg::{TestAuthority, TestDatabase};
use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, IsCa, KeyPair};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use wire::access::OrganisationId;

use super::{Identity, Opener, Reader, local};

/// A workload's identity that a test gives, which answers at once, so that a test whose clock stands still waits for nothing that the clock would end.
pub(crate) struct Handing {
    /// Its answers, one for each ask, in order. Once they run out, the workload has no identity.
    answers: Mutex<VecDeque<Result<Credentials, NoCredentials>>>,
    /// What it tells the test by, with the region that each ask was for.
    tell: UnboundedSender<Region>,
}

impl Identity for Handing {
    fn credentials<'a>(
        &'a self,
        region: &'a Region,
    ) -> Pin<Box<dyn Future<Output = Result<Credentials, NoCredentials>> + Send + 'a>> {
        // A test that waits for no more asks has dropped its end.
        let _ = self.tell.send(region.clone());
        let answer = self.answers.lock().unwrap().pop_front();
        Box::pin(ready(answer.unwrap_or(Err(NoCredentials::Missing))))
    }
}

/// Returns an identity that gives `answers`, and where the test hears of each ask.
pub(crate) fn handing<const N: usize>(
    answers: [Result<Credentials, NoCredentials>; N],
) -> (Arc<Handing>, UnboundedReceiver<Region>) {
    let (tell, asked) = mpsc::unbounded_channel();
    let answers = Mutex::new(VecDeque::from(answers));
    (Arc::new(Handing { answers, tell }), asked)
}

/// Returns what opens the database of a test that logs in by its address's own password: in an environment that names no region, for a workload with no identity.
pub(crate) fn opener() -> Opener {
    let (identity, _) = handing([]);
    Opener {
        regions: [None, None],
        clock: || Timestamp::UNIX_EPOCH,
        identity,
    }
}

/// Returns the database at `address` as a command is given it whose line names no login: by the password that the address holds.
pub(crate) fn by_password(address: impl Into<String>) -> DatabaseGiven {
    DatabaseGiven {
        address: address.into(),
        login: DatabaseLogin::Password,
    }
}

/// The host that a login by a token names in a test, which no name service is asked for: its address gives the loopback address beside it.
const HOST: &str = "db.example";

/// The region that a test's tokens are signed for.
const REGION: &str = "eu-west-2";

/// The program's clock in a test of a login by a token, which stands still, so that the test signs the same tokens as the program.
fn clock() -> Timestamp {
    "2026-01-02T03:04:05Z".parse().unwrap()
}

/// Returns what opens the database of a test that logs in by a token: in an environment that names [`REGION`], and another where it is not to be read, at the time of [`clock`], for the workload whose identity is `identity`.
pub(crate) fn signing(identity: Arc<Handing>) -> Opener {
    Opener {
        regions: [REGION, "us-east-1"].map(|region| Some(region.into())),
        clock,
        identity,
    }
}

/// Returns made-up credentials that end, the `nth` that a test's workload is given.
pub(crate) fn made_up(nth: u8) -> Credentials {
    let [id, secret, session] =
        ["KEY-ID", "secret", "session"].map(|part| format!("made-up-{part}-{nth}"));
    Credentials::new(id, secret).temporary(session)
}

/// Returns the text of the token that [`signing`] logs in by as `role` to [`HOST`] at `port`, where the workload has the credentials that [`made_up`] makes of `nth`.
pub(crate) fn token(role: &str, port: u16, nth: u8) -> String {
    let login = Login::new(HOST, port, role, Region::read(REGION).unwrap()).unwrap();
    let token = Token::sign(&login, &made_up(nth), clock()).unwrap();
    token.reveal().to_owned()
}

/// Returns the database `name` of the server at `port` of the loopback address, as a command is given it whose line asks for a login by a token: its user is `role`, and it checks the server against the authority in `file`.
pub(crate) fn by_token(role: &str, port: u16, name: &str, file: &TestAuthority) -> DatabaseGiven {
    let file = file.path().display();
    DatabaseGiven {
        address: format!(
            "postgresql://{role}@{HOST}:{port}/{name}?hostaddr=127.0.0.1&sslmode=verify-full&sslrootcert={file}"
        ),
        login: DatabaseLogin::Token,
    }
}

/// Returns a new authority, and a certificate for `hosts` that it signed, with its key.
pub(crate) fn issued(
    hosts: &[&str],
) -> (
    CertifiedIssuer<'static, KeyPair>,
    rcgen::Certificate,
    KeyPair,
) {
    let mut params = CertificateParams::new(Vec::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let authority = CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap();
    let key = KeyPair::generate().unwrap();
    let hosts: Vec<String> = hosts.iter().map(|&host| host.to_owned()).collect();
    let params = CertificateParams::new(hosts).unwrap();
    let certificate = params.signed_by(&key, &authority).unwrap();
    (authority, certificate, key)
}

/// Returns a new authority's certificate, in a file of the test's, and a certificate for [`HOST`] that it signed, with its key.
pub(crate) fn certified() -> (TestAuthority, rcgen::Certificate, KeyPair) {
    let (authority, certificate, key) = issued(&[HOST]);
    let file = TestAuthority::write(&authority.pem()).unwrap();
    (file, certificate, key)
}

/// The environment gives a password where `PGPASSWORD` is set and not empty, as the driver reads it.
///
/// Scenario: the program's reader is made of an environment whose `PGPASSWORD` is not set, is empty, and holds a text.
///
/// Expected behavior:
/// - the last alone gives a password.
#[test]
fn an_empty_password_variable_gives_no_password() {
    let gives = [None, Some(""), Some("made-up")].map(|held| {
        let reader = Reader {
            variable: None,
            beside: held.map(OsString::from),
        };
        reader.gives_password()
    });

    assert_eq!(gives, [false, false, true]);
}

/// The program binds the database that it builds the stores of the organisation that `up` makes from to one organisation, `local`, whose id is a key, and each transaction of it sets that key.
///
/// Scenario: an empty test database is bound as `up` binds its own, and a transaction of it is begun.
///
/// Expected behavior:
/// - the bound database's key is `local`, which reads as an organisation's id;
/// - the transaction says that it set the key `local`.
#[tokio::test]
async fn the_stores_are_bound_to_the_one_organisation() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();

    let bound = local(test.database()).unwrap();
    let transaction = bound.begin().await.unwrap();
    let set = transaction.key().map(|key| key.as_str().to_owned());
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(bound.key().as_str(), "local");
    assert!(bound.key().as_str().parse::<OrganisationId>().is_ok());
    assert_eq!(set.as_deref(), Some("local"));
}
