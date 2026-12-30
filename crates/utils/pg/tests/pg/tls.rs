// SPDX-License-Identifier: Apache-2.0
//! A connection over TLS: which addresses ask for one that is taken, and which server it then believes.
//!
//! One case has no test here: a server whose certificate names the address's own host and is signed by a root of the system's, another than the address names. It is not refused, since this version of the driver believes the system's roots too, as `src/tls.rs` says; so no test can hold that it is.

use firstorder_pg::{Address, Asker, Database, Failure, Met, TestAuthority, TestServer, Unread};
use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};

mod password;

/// The host that each address of these tests names, which no name service is asked for: the address gives the loopback address beside it.
pub(crate) const HOST: &str = "db.example";

/// Returns a new authority of the name `name`, with a key of its own.
fn authority_of(name: &str) -> CertifiedIssuer<'static, KeyPair> {
    let mut params = CertificateParams::new(Vec::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.distinguished_name.push(DnType::CommonName, name);
    CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap()
}

/// Returns a new authority, with its key.
pub(crate) fn authority() -> CertifiedIssuer<'static, KeyPair> {
    authority_of("the named authority")
}

/// Returns a new certificate for `host`, signed by `authority`, and its key, in one text of PEM.
pub(crate) fn proof(host: &str, authority: &CertifiedIssuer<'static, KeyPair>) -> String {
    let key = KeyPair::generate().unwrap();
    let certificate = CertificateParams::new(vec![host.to_owned()])
        .unwrap()
        .signed_by(&key, authority)
        .unwrap();
    format!("{}{}", certificate.pem(), key.serialize_pem())
}

/// Returns the address of [`HOST`] on the port of `server`, with the parameters `asked`.
pub(crate) fn address(server: &TestServer, asked: &str) -> Address {
    let port = server.port();
    Address::read(&format!(
        "postgresql://keeper@{HOST}:{port}/served?hostaddr=127.0.0.1{asked}"
    ))
    .unwrap()
}

/// Returns the parameters that ask for a server that is checked against the authority's certificate in `file`.
pub(crate) fn checked(file: &TestAuthority) -> String {
    format!("&sslmode=verify-full&sslrootcert={}", file.path().display())
}

/// Opens the database at `address`.
pub(crate) async fn opened(address: &Address) -> Result<Database, Failure> {
    Database::open(address).await
}

/// Opens the database at `address`, and returns why it was not opened.
async fn unopened(address: &Address) -> Option<Failure> {
    opened(address).await.err()
}

/// Returns why a text of [`HOST`] with the parameters `asked` is not read.
fn unread(asked: &str) -> Option<Unread> {
    Address::read(&format!("postgresql://keeper@{HOST}/served?{asked}")).err()
}

/// A server is believed whose certificate names the address's host and is signed by the authority that the address names.
///
/// Scenario: a stand-in server shows a certificate for `db.example`, signed by an authority that the test made, whose certificate stands in a file; a database is opened at an address of `db.example` that asks for `verify-full` and names the file.
///
/// Expected behavior:
/// - the database is opened;
/// - the server was asked for TLS, and its certificate was taken.
#[tokio::test]
async fn a_server_is_believed_by_the_named_authority_and_its_own_name() {
    let authority = authority();
    let file = TestAuthority::write(&authority.pem()).unwrap();
    let mut server = TestServer::start(Some(&proof(HOST, &authority)))
        .await
        .unwrap();

    let failure = unopened(&address(&server, &checked(&file))).await;

    assert_eq!(failure, None);
    assert_eq!(server.met().await, Some(Met::Tls));
}

/// A server is refused whose certificate is signed by an authority that neither the address nor the system names, though that authority takes the name of the one that the address names.
///
/// Scenario: a stand-in server shows a certificate for `db.example`, signed by an authority that the test made, of another name than the one whose certificate the address names; then one signed by an authority of the same name, with a key of its own.
///
/// Expected behavior:
/// - neither opens the database: `Failure::Unbelieved`, since a server was reached and its certificate refused, whose words say of the first that who issued the certificate is not known, and of the second that its signature is bad;
/// - each server was refused before a connection was opened.
#[tokio::test]
async fn a_server_of_another_authority_is_refused() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let others = [
        (authority_of("another authority"), "UnknownIssuer"),
        (authority(), "BadSignature"),
    ];

    for (other, why) in others {
        let mut server = TestServer::start(Some(&proof(HOST, &other))).await.unwrap();

        let failure = unopened(&address(&server, &checked(&file))).await;

        assert_eq!(
            failure,
            Some(Failure::Unbelieved {
                words: format!(
                    "error communicating with database: invalid peer certificate: {why}"
                ),
            })
        );
        assert_eq!(server.met().await, Some(Met::Refused), "{why}");
    }
}

/// A server is refused whose certificate names another host than the address, though the authority that the address names signed it.
///
/// Scenario: a stand-in server shows a certificate for `other.example`, signed by the authority whose certificate the address of `db.example` names.
///
/// Expected behavior:
/// - the database is not opened: `Failure::Unbelieved`, whose words say that the certificate is not valid for the name `db.example`;
/// - the server was refused before a connection was opened.
#[tokio::test]
async fn a_server_whose_certificate_names_another_host_is_refused() {
    let authority = authority();
    let file = TestAuthority::write(&authority.pem()).unwrap();
    let mut server = TestServer::start(Some(&proof("other.example", &authority)))
        .await
        .unwrap();

    let failure = unopened(&address(&server, &checked(&file))).await;

    assert_eq!(
        failure,
        Some(Failure::Unbelieved {
            words: "error communicating with database: invalid peer certificate: certificate not valid for name \"db.example\"; certificate is only valid for DnsName(\"other.example\")"
                .to_owned(),
        })
    );
    assert_eq!(server.met().await, Some(Met::Refused));
}

/// A connection that breaks over TLS once its server was believed is lost, and is no refused certificate, so that a caller tries again, or says that it does not know what was kept.
///
/// Scenario: a stand-in server shows a certificate for `db.example` that the authority named by the address signed, opens the connection, and answers what is said over it with a record that does not decrypt; a database is opened there, and a transaction begun on it.
///
/// Expected behavior:
/// - the database is opened, over TLS;
/// - the transaction is not begun: `Failure::Lost`.
#[tokio::test]
async fn a_connection_that_breaks_once_its_server_was_believed_is_lost() {
    let authority = authority();
    let file = TestAuthority::write(&authority.pem()).unwrap();
    let mut server = TestServer::spoiling(&proof(HOST, &authority))
        .await
        .unwrap();

    let database = opened(&address(&server, &checked(&file))).await.unwrap();
    let failure = database.begin().await.err();

    assert_eq!(server.met().await, Some(Met::Tls));
    assert_eq!(failure, Some(Failure::Lost));
}

/// A server that ends the handshake of TLS with an alert was reached and refused the program, so it is told as one that declined, and not as a connection that was lost, which a caller would try again.
///
/// Scenario: a stand-in server says that it speaks TLS, and answers the client's first words with the alert of a server that has no terms in common with it; the address asks for `verify-full` and names an authority's certificate.
///
/// Expected behavior:
/// - the database is not opened: `Failure::Declined`, whose words name the alert;
/// - no connection was opened.
#[tokio::test]
async fn a_server_that_ends_the_handshake_with_an_alert_declined() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let mut server = TestServer::declining().await.unwrap();

    let failure = unopened(&address(&server, &checked(&file))).await;

    assert_eq!(
        failure,
        Some(Failure::Declined {
            words: "error communicating with database: received fatal alert: HandshakeFailure"
                .to_owned(),
        })
    );
    assert_eq!(server.met().await, Some(Met::Refused));
}

/// A server that speaks no TLS is refused where the address asks for a server that is checked, and is never spoken to plain in its place.
///
/// Scenario: a stand-in server answers that it speaks no TLS to an address that asks for `verify-full` and names an authority's certificate.
///
/// Expected behavior:
/// - the database is not opened: `Failure::Reported` with no code, whose words say that the server does not support TLS;
/// - the client went without asking for a connection.
#[tokio::test]
async fn a_server_that_speaks_no_tls_is_refused_where_the_address_asks_for_one_that_is_checked() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let mut server = TestServer::start(None).await.unwrap();

    let failure = unopened(&address(&server, &checked(&file))).await;

    assert_eq!(
        failure,
        Some(Failure::Reported {
            code: None,
            words: "error occurred while attempting to establish a TLS connection: server does not support TLS"
                .to_owned(),
        })
    );
    assert_eq!(server.met().await, Some(Met::Refused));
}

/// An address that asks for no TLS connects plain, to a server that offers TLS too, so that no connection is encrypted to a server that nothing checked.
///
/// Scenario: a stand-in server that would speak TLS is given addresses that name no `sslmode`, and `disable`, `allow` and `prefer`.
///
/// Expected behavior:
/// - each opens the database;
/// - each time, the server was asked for no TLS.
#[tokio::test]
async fn an_address_that_asks_for_no_tls_connects_plain_to_a_server_that_offers_it() {
    let mut server = TestServer::start(Some(&proof(HOST, &authority())))
        .await
        .unwrap();

    for asked in ["", "&sslmode=disable", "&sslmode=allow", "&sslmode=prefer"] {
        let failure = unopened(&address(&server, asked)).await;

        assert_eq!(failure, None, "{asked}");
        assert_eq!(server.met().await, Some(Met::Plain), "{asked}");
    }
}

/// An address that asks for TLS in a mode that does not check the server's certificate and its name is not read, whether it names an authority's certificate or not.
///
/// Scenario: addresses are read that ask for `require` and `verify-ca`, by each name that the driver reads the mode by, and then with an authority's certificate that reads.
///
/// Expected behavior:
/// - each is `Unread::Unchecked`, asked by the address;
/// - its sentence says that the address asks for TLS by its `sslmode` and does not check the server, and its fix says to ask for `verify-full` and give `sslrootcert`, or to leave `sslmode` out.
#[test]
fn an_address_whose_mode_of_tls_checks_no_server_is_not_read() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let named = format!("sslrootcert={}", file.path().display());

    for mode in ["require", "verify-ca"] {
        for asked in [
            format!("sslmode={mode}"),
            format!("ssl-mode={mode}"),
            format!("sslmode={mode}&{named}"),
        ] {
            assert_eq!(
                unread(&asked),
                Some(Unread::Unchecked(Asker::Address)),
                "{asked}"
            );
        }
    }
    let unchecked = Unread::Unchecked(Asker::Address);
    assert_eq!(
        unchecked.to_string(),
        "The address asks for TLS, by its `sslmode`, in a mode that does not check that the server is the one that it names: the program speaks TLS to its database by `verify-full` alone."
    );
    assert_eq!(
        unchecked.fix(),
        Some(
            "Set `sslmode` to `verify-full` in the database's address, and give its `sslrootcert` the path of the certificate, in PEM, of the authority that signs the server's; or leave `sslmode` out for a connection with no TLS."
        )
    );
}

/// An address that asks for a server that is checked, and names no authority's certificate to check it against, is not read.
///
/// Scenario: an address is read that asks for `verify-full` and names no certificate.
///
/// Expected behavior:
/// - it is `Unread::NoAuthority`, asked by the address;
/// - its sentence says that no authority's certificate is named, and its fix says to give `sslrootcert`.
#[test]
fn an_address_that_names_no_authority_to_check_the_server_against_is_not_read() {
    let missing = Unread::NoAuthority(Asker::Address);

    assert_eq!(unread("sslmode=verify-full"), Some(missing));
    assert_eq!(
        missing.to_string(),
        "The address asks for a server that is checked, by its `sslmode`, and names no authority's certificate to check it against."
    );
    assert_eq!(
        missing.fix(),
        Some(
            "Give the database's address `sslrootcert`, the path of the certificate, in PEM, of the authority that signs the server's; or leave `sslmode` out for a connection with no TLS."
        )
    );
}

/// An address whose authority's file is not there, or holds no certificate that reads, is not read, so that the server is never checked against the system's roots alone.
///
/// Scenario: addresses are read that ask for `verify-full` and name a file that is not there, one that holds nothing, one that holds words, and one that holds an authority's certificate and then one that is cut short; then files whose PEM is whole and whose content is no certificate: a few bytes between the two marks, the two marks alone, an authority's certificate that lost one of its lines, and one that reads with the few bytes after it; then one that names a file of a certificate that reads and, after it, by each other name that the driver reads it by, the file that is not there.
///
/// Expected behavior:
/// - each is `Unread::AuthorityUnread`;
/// - its sentence and its fix name `sslrootcert`, and neither holds the file's path.
#[test]
fn an_address_whose_authority_does_not_read_is_not_read() {
    let absent = "/firstorder-no-such-folder/authority.pem";
    let certificate = authority().pem();
    let cut = format!("{certificate}-----BEGIN CERTIFICATE-----\nMIIB\n");
    let framed = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
    let marks = "-----BEGIN CERTIFICATE-----\n-----END CERTIFICATE-----\n";
    let lost: String = certificate
        .split_inclusive('\n')
        .enumerate()
        .filter(|(line, _)| *line != 2)
        .map(|(_, text)| text)
        .collect();
    let followed = format!("{certificate}{framed}");
    let files = ["", "no certificate", &cut, framed, marks, &lost, &followed]
        .map(|text| TestAuthority::write(text).unwrap());
    let good = TestAuthority::write(&certificate).unwrap();
    let good = good.path().display();
    let mut asked = vec![format!("sslrootcert={absent}")];
    asked.extend(
        files
            .iter()
            .map(|file| format!("sslrootcert={}", file.path().display())),
    );
    asked.extend(
        ["sslrootcert", "ssl-root-cert", "ssl-ca"]
            .map(|name| format!("sslrootcert={good}&{name}={absent}")),
    );

    for asked in asked {
        assert_eq!(
            unread(&format!("sslmode=verify-full&{asked}")),
            Some(Unread::AuthorityUnread),
            "{asked}"
        );
    }
    let unreadable = Unread::AuthorityUnread;
    assert_eq!(
        unreadable.to_string(),
        "The address's `sslrootcert` names no authority's certificate that reads: its file is not there, may not be read, or does not hold certificates in PEM."
    );
    assert_eq!(
        unreadable.fix(),
        Some(
            "See that the file that `sslrootcert` names is there, that the program may read it, and that it holds the authority's certificate in PEM."
        )
    );
}

/// An address that names an authority's certificate and asks for no check of the server is not read, since its connection would be plain.
///
/// Scenario: addresses are read that name an authority's certificate that reads, and no `sslmode`, or `disable`, `allow` or `prefer`.
///
/// Expected behavior:
/// - each is `Unread::AuthorityUnasked`;
/// - its sentence says that the check is not asked for, and its fix says to ask for `verify-full`, or to leave `sslrootcert` out.
#[test]
fn an_address_that_names_an_authority_and_asks_for_no_check_is_not_read() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let unasked = Unread::AuthorityUnasked;

    for mode in ["", "&sslmode=disable", "&sslmode=allow", "&sslmode=prefer"] {
        let asked = format!("sslrootcert={}{mode}", file.path().display());

        assert_eq!(unread(&asked), Some(unasked), "{asked}");
    }
    assert_eq!(
        unasked.to_string(),
        "The address names an authority's certificate, by its `sslrootcert`, and does not ask for the server to be checked against it."
    );
    assert_eq!(
        unasked.fix(),
        Some(
            "Set `sslmode` to `verify-full` in the database's address; or leave `sslrootcert` out for a connection with no TLS."
        )
    );
}
