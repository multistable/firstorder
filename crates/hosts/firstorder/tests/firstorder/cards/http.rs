// SPDX-License-Identifier: Apache-2.0
//! The client's transport over HTTP, against a listener of the test's own that answers one call as the test writes it, and starts no program. They stand here because a test of the command line's row may open no socket: the client's own crate holds the client over a stand-in transport.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use client::{CALL, Client, Filed, Http, Server, Stop, found};
use serde_json::{Value, json};
use wire::board::{CardView, Command, CommandKey, Create};
use wire::{Code, Credentials, CredentialsFile, Envelope, Refusal, Sample};

/// The token that every call of these tests carries, but where a test says another: one that names the organisation `acme`.
pub(super) const TOKEN: &str = "fo_laptop_acme_xxxx";

/// A listener on a port of the system's choosing, which takes one connection, reads its request whole and answers it with the bytes that the test gave, as far as the client reads them, then closes it.
pub(crate) struct Canned {
    /// Its address, as `http://127.0.0.1:<port>`, or as `https://` where it speaks TLS.
    pub(crate) address: String,
    /// The request that it read, once it has answered.
    asked: JoinHandle<Vec<u8>>,
}

impl Canned {
    /// Returns the listener that answers `answer`, nothing where it is empty.
    pub(crate) fn answering(answer: &'static [u8]) -> Self {
        Self::taking("http", move |mut connection| {
            answered(&mut connection, answer)
        })
    }

    /// Returns the listener at an address of `scheme` that hands `take` the one connection that it takes, and is given by it the request that it read.
    pub(super) fn taking(
        scheme: &str,
        take: impl FnOnce(TcpStream) -> Vec<u8> + Send + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("{scheme}://{}", listener.local_addr().unwrap());
        let asked = thread::spawn(move || {
            let (connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            take(connection)
        });
        Self { address, asked }
    }

    /// Returns the request that the listener read, lowered to small letters.
    pub(crate) fn asked(self) -> String {
        String::from_utf8(self.asked.join().unwrap())
            .unwrap()
            .to_lowercase()
    }

    /// Returns the request that the listener read, as [`asked`](Self::asked) does, or nothing where no client called it by now: the test then makes a connection of its own, which says nothing, so that the listener waits for no other.
    pub(crate) fn heard(self) -> String {
        let (_, at) = self.address.split_once("://").unwrap();
        // One that a client called may have closed already.
        drop(TcpStream::connect(at));
        self.asked()
    }
}

/// Returns the request that `connection` sends, once it was answered `answer`.
pub(crate) fn answered(connection: &mut (impl Read + Write), answer: &[u8]) -> Vec<u8> {
    let asked = request(connection);
    // A client that reads no further than its bound may close the connection before the whole answer is written.
    connection.write_all(answer).ok();
    asked
}

/// Returns the request that `connection` sends, its head and a body as long as its `content-length` says.
fn request(connection: &mut impl Read) -> Vec<u8> {
    let mut read = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let head = read.windows(4).position(|four| four == b"\r\n\r\n");
        if let Some(end) = head {
            let text = String::from_utf8_lossy(&read[..end]).to_lowercase();
            let length = text
                .lines()
                .find_map(|line| line.strip_prefix("content-length:"))
                .map_or(0, |length| length.trim().parse::<usize>().unwrap());
            if read.len() >= end + 4 + length {
                return read;
            }
        }
        let count = connection.read(&mut chunk).unwrap();
        if count == 0 {
            return read;
        }
        read.extend_from_slice(&chunk[..count]);
    }
}

/// Returns the transport to the server at `address`, from the environment, with the token of these tests, and the program's bound on a call.
fn http(address: &str) -> Http {
    bounded(address, CALL)
}

/// Returns the transport to the server at `address`, from the environment, with the token of these tests, each of whose calls takes `bound` at most.
fn bounded(address: &str, bound: Duration) -> Http {
    Http::new(server(address), bound)
}

/// Returns the server at `address`, from the environment, with the token of these tests, or why it is none.
pub(super) fn server(address: &str) -> Result<Server, Box<Stop>> {
    found(Some(address.into()), Some(TOKEN.into()), || {
        Filed::Missing(None)
    })
}

/// Returns an address where nothing listens: a port that the system gave, and then took back.
pub(crate) fn nowhere() -> String {
    let gone = TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", gone.local_addr().unwrap())
}

/// Returns `stop`'s refusal and its fix, written as JSON, as the command line prints them.
pub(super) fn said(stop: &Stop) -> Value {
    json!({"error": serde_json::to_value(&stop.refusal).unwrap(), "fix": stop.fix})
}

/// Returns an answer of `status`, its reason `reason`, holding `body`.
pub(crate) fn answer(status: &str, body: &str) -> &'static [u8] {
    let written = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    Box::leak(written.into_bytes().into_boxed_slice())
}

/// An envelope is read whatever its status: a card at 200, and a refusal at 409, whole. A read is a `GET` of the card with the token, and a create a `POST` of the card with the token and its key.
///
/// Scenario: the client reads a card from a listener that answers the card view of the samples at 200; then creates a card, which a listener refuses at 409 with `duplicate`, its sentence and its fix.
///
/// Expected behavior:
/// - the card read is the card answered, and the request was `GET /v1/orgs/acme/cards/ABC-1` with the token;
/// - the create is refused with that refusal and that fix, and the request was `POST /v1/orgs/acme/cards` with the token, the key and the card as JSON.
#[test]
fn an_envelope_is_read_whatever_its_status() {
    let card = CardView::samples().remove(0);
    let envelope = Envelope::answered("card", card.clone(), Vec::new());
    let listener = Canned::answering(answer("200 OK", &serde_json::to_string(&envelope).unwrap()));

    let read = Client::new(&http(&listener.address)).card("ABC-1").unwrap();

    assert_eq!(read.value, card);
    let asked = listener.asked();
    assert!(
        asked.starts_with("get /v1/orgs/acme/cards/abc-1 http/1.1\r\n"),
        "{asked}"
    );
    assert!(
        asked.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
        "{asked}"
    );

    let refusal = Refusal::new(Code::Duplicate, "Another key's card holds this id.");
    let refused = Envelope::<()>::refused(
        "create",
        refusal.clone(),
        "Make the card under a key of its own.",
        Vec::new(),
    );
    let listener = Canned::answering(answer(
        "409 Conflict",
        &serde_json::to_string(&refused).unwrap(),
    ));
    let key: CommandKey = "k1".parse().unwrap();
    let create: Create =
        serde_json::from_value(json!({"id": client::card(&key), "title": "Flaky", "tags": []}))
            .unwrap();

    let stop = Client::new(&http(&listener.address))
        .create(&create, &key)
        .unwrap_err();

    let expected = Stop {
        refusal: Box::new(refusal),
        fix: Some("Make the card under a key of its own.".to_owned()),
    };
    assert_eq!(*stop, expected);
    let asked = listener.asked();
    assert!(
        asked.starts_with("post /v1/orgs/acme/cards http/1.1\r\n"),
        "{asked}"
    );
    assert!(
        asked.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
        "{asked}"
    );
    assert!(asked.contains("\r\nidempotency-key: k1\r\n"), "{asked}");
    assert!(
        asked.ends_with(&serde_json::to_string(&create).unwrap().to_lowercase()),
        "{asked}"
    );
}

/// Each call asks the organisation that its own token names, and never another's: a token's organisation goes with that token, wherever both were found and whatever else is there.
///
/// Scenario: a create, a comment and a read are each made with a token of `beta` from the environment, while the credentials file, which is not read, holds a token of `acme`; then a read with the file's token alone.
///
/// Expected behavior:
/// - the first three are sent to the paths of `beta`, each with the token of `beta`;
/// - the last is sent to the path of `acme`, with the token of `acme`.
#[test]
fn a_tokens_organisation_goes_with_that_token() {
    let theirs = "fo_laptop_beta_yyyy";
    let key: CommandKey = "k1".parse().unwrap();
    let create: Create =
        serde_json::from_value(json!({"id": client::card(&key), "title": "Flaky", "tags": []}))
            .unwrap();
    let comment: Command = serde_json::from_value(json!({"command": "comment", "args": {"comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words."}})).unwrap();
    let sent = |variables: bool, call: &dyn Fn(&Client<'_>)| {
        let listener = Canned::answering(answer("200 OK", "{}"));
        let file = Filed::Read {
            path: "/home/ada/.config/firstorder/credentials.toml".to_owned(),
            credentials: CredentialsFile {
                first: Credentials {
                    url: listener.address.clone(),
                    token: TOKEN.to_owned(),
                },
                others: Vec::new(),
            },
        };
        let url = variables.then(|| listener.address.clone().into());
        let token = variables.then(|| theirs.into());
        call(&Client::new(&Http::new(found(url, token, || file), CALL)));
        listener.asked()
    };

    let asked = [
        sent(true, &|client| drop(client.create(&create, &key))),
        sent(true, &|client| {
            drop(client.send("ABC-1", &comment, &key, None));
        }),
        sent(true, &|client| drop(client.card("ABC-1"))),
        sent(false, &|client| drop(client.card("ABC-1"))),
    ];

    let expected = [
        ("post /v1/orgs/beta/cards http/1.1\r\n", theirs),
        (
            "post /v1/orgs/beta/cards/abc-1/comment http/1.1\r\n",
            theirs,
        ),
        ("get /v1/orgs/beta/cards/abc-1 http/1.1\r\n", theirs),
        ("get /v1/orgs/acme/cards/abc-1 http/1.1\r\n", TOKEN),
    ];
    for (asked, (opening, token)) in asked.iter().zip(expected) {
        assert!(asked.starts_with(opening), "{asked}");
        assert!(
            asked.contains(&format!("\r\nauthorization: bearer {token}\r\n")),
            "{asked}"
        );
    }
}

/// An answer that is no envelope is `usage`, naming the address's variable, with its status in `details`; but one of the 5xx kind is `away`, and so is a gateway's 408 or 429, by which it asks for the same call later. A redirect is no envelope, and is not followed.
///
/// Scenario: the client reads a card from listeners that answer HTTP's own 400, 414 and 431 with no body, a page at 200, a 302 to a second listener, a gateway's page at 408 and at 429, a page at 499, 500, 502 and 599, the edges of the 5xx kind and a gateway's, and one at 600.
///
/// Expected behavior:
/// - each but 408, 429 and those of the 5xx kind is `usage`, naming `FIRSTORDER_URL`, with its status in `details`, and the fix to name the server's address, 499 and 600 among them;
/// - 408, 429, 500, 502 and 599 are `away`, with the status, and the fix to read the card again;
/// - the second listener is never called.
#[test]
fn what_is_no_envelope_is_refused_by_its_status() {
    let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
    elsewhere.set_nonblocking(true).unwrap();
    let moved = format!(
        "HTTP/1.1 302 Found\r\nlocation: http://{}/v1/orgs/acme/cards/ABC-1\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
        elsewhere.local_addr().unwrap()
    );
    let answers = [
        (answer("400 Bad Request", ""), 400),
        (answer("414 URI Too Long", ""), 414),
        (answer("431 Request Header Fields Too Large", ""), 431),
        (answer("200 OK", "<html>Welcome</html>"), 200),
        (&*Box::leak(moved.into_bytes().into_boxed_slice()), 302),
        (answer("408 Request Timeout", "<html>Too slow</html>"), 408),
        (
            answer("429 Too Many Requests", "<html>Too many</html>"),
            429,
        ),
        (answer("499 Client Closed", "<html>Closed</html>"), 499),
        (
            answer("500 Internal Server Error", "<html>Error</html>"),
            500,
        ),
        (answer("502 Bad Gateway", "<html>Bad gateway</html>"), 502),
        (answer("599 Network Timeout", "<html>Timeout</html>"), 599),
        (answer("600 Beyond", "<html>Beyond</html>"), 600),
    ];

    for (canned, status) in answers {
        let listener = Canned::answering(canned);
        let address = listener.address.clone();

        let stop = Client::new(&http(&address)).card("ABC-1").unwrap_err();

        let usage = json!({
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("What answered at `{address}`, the address that `FIRSTORDER_URL` holds, answered {status}, and not as the server does."),
                "retryable": false,
                "details": {"status": status},
            },
            "fix": "Give `FIRSTORDER_URL` the server's address, as `https://<host>`, or as `http://127.0.0.1:7171`, which `up` says once it serves.",
        });
        let away = json!({
            "error": {
                "code": "away",
                "class": "transient",
                "message": format!("What answered at `{address}` answered {status}, and not as the server does."),
                "retryable": true,
                "details": {"status": status},
            },
            "fix": "Read the card again once the server answers.",
        });
        let expected = if [408, 429, 500, 502, 599].contains(&status) {
            away
        } else {
            usage
        };
        assert_eq!(said(&stop), expected, "{status}");
        listener.asked();
    }
    let called = elsewhere.accept().map(|_| ()).map_err(|error| error.kind());
    assert_eq!(called, Err(ErrorKind::WouldBlock));
}

/// A call that nothing answers is `away`: where nothing listens, where the name of the address is not found, and where the connection ends before any answer.
///
/// Scenario: the client reads a card at an address where nothing listens; at one of a name under `.invalid`, which the internet's own rules give to nobody, so that no lookup finds it, whoever the machine asks; and from a listener that reads the request and closes the connection with no answer.
///
/// Expected behavior:
/// - each is `away`, naming the address, with the fix to read the card again;
/// - the first two say by their reason, `no_connection`, that nothing took the call, and the third gives no reason.
#[test]
fn a_call_that_nothing_answers_is_away() {
    let listener = Canned::answering(b"");
    let ended = listener.address.clone();

    for (address, reason) in [
        (nowhere(), Some("no_connection")),
        ("https://board.invalid".to_owned(), Some("no_connection")),
        (ended, None),
    ] {
        // No call gets as far as a certificate, so none is believed, and the machine's store is not read.
        let http = Http::believing(server(&address), CALL, b"");
        let stop = Client::new(&http).card("ABC-1").unwrap_err();

        let said = said(&stop);
        assert_eq!(said["error"]["code"], "away", "{said}");
        let message = said["error"]["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("The server at `{address}` did not answer: ")),
            "{said}"
        );
        assert_eq!(said["fix"], "Read the card again once the server answers.");
        assert_eq!(stop.refusal.reason(), reason, "{said}");
    }
    listener.asked();
}

/// The fix of `away` is worded by the call: a write is sent again under the same key, which the fix names, so that the server answers it from its receipt and writes it once; a read is read again, and asks for no key.
///
/// Scenario: a create under the key `k1` and a read of a card each meet a listener that answers 502 with a gateway's page, and an address where nothing listens.
///
/// Expected behavior:
/// - each is `away`;
/// - the create's fix names its key, `k1`, and sends the command again under it;
/// - the read's fix reads the card again, and names no key.
#[test]
fn the_fix_of_away_names_a_writes_key_and_none_for_a_read() {
    let key: CommandKey = "k1".parse().unwrap();
    let create: Create =
        serde_json::from_value(json!({"id": client::card(&key), "title": "Flaky", "tags": []}))
            .unwrap();
    let write = "Send the command again under the same key, `k1`, once the server answers: it is then answered from its receipt, and written once.";
    let read = "Read the card again once the server answers.";

    let gateway = || Canned::answering(answer("502 Bad Gateway", "<html>Bad gateway</html>"));
    let answering = gateway();
    let created = Client::new(&http(&answering.address)).create(&create, &key);
    answering.asked();
    let answering = gateway();
    let shown = Client::new(&http(&answering.address)).card("ABC-1");
    answering.asked();
    let address = nowhere();
    let calls = [
        (created.map(|_| ()), write),
        (shown.map(|_| ()), read),
        (
            Client::new(&http(&address))
                .create(&create, &key)
                .map(|_| ()),
            write,
        ),
        (Client::new(&http(&address)).card("ABC-1").map(|_| ()), read),
    ];

    for (called, fix) in calls {
        let stop = called.unwrap_err();
        assert_eq!(said(&stop)["error"]["code"], "away", "{}", said(&stop));
        assert_eq!(stop.fix.as_deref(), Some(fix));
    }
}

/// What answers in no HTTP, or with a body past the bound, is no envelope: neither is `away`, since another try meets it again. A body past the bound is said by its status, as any answer that is no envelope, though it would read as one whole.
///
/// Scenario: the client reads a card from a listener that answers a line that is no HTTP, and from one that answers 200 with an envelope of 11 MiB: the card view of the samples, with a field of a newer server that long, which would read as the card were it read whole.
///
/// Expected behavior:
/// - the first is `usage`, saying that what answered does not answer as the server does, with the fix to name the server's address;
/// - the second is `usage`, as `unread` says an answer of 200, with its status in `details`.
#[test]
fn what_answers_in_no_http_or_past_the_bound_is_no_envelope() {
    let listener = Canned::answering(b"SSH-2.0-OpenSSH_9.9\r\n\r\n");
    let address = listener.address.clone();

    let stop = Client::new(&http(&address)).card("ABC-1").unwrap_err();
    listener.asked();

    let no_http = said(&stop);
    assert_eq!(no_http["error"]["code"], "usage", "{no_http}");
    let message = no_http["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("What answered at `{address}`, the address that `FIRSTORDER_URL` holds, does not answer as the server does: ")),
        "{no_http}"
    );
    assert_eq!(
        no_http["fix"],
        "Give `FIRSTORDER_URL` the server's address, as `https://<host>`, or as `http://127.0.0.1:7171`, which `up` says once it serves."
    );

    let mut view = serde_json::to_value(CardView::samples().remove(0)).unwrap();
    view["newer"] = Value::from("x".repeat(11 * 1024 * 1024));
    let long = Envelope::answered("card", view, Vec::new());
    let listener = Canned::answering(answer("200 OK", &serde_json::to_string(&long).unwrap()));
    let address = listener.address.clone();

    let stop = Client::new(&http(&address)).card("ABC-1").unwrap_err();
    listener.asked();

    assert_eq!(
        said(&stop),
        json!({
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("What answered at `{address}`, the address that `FIRSTORDER_URL` holds, answered 200, and not as the server does."),
                "retryable": false,
                "details": {"status": 200},
            },
            "fix": "Give `FIRSTORDER_URL` the server's address, as `https://<host>`, or as `http://127.0.0.1:7171`, which `up` says once it serves.",
        })
    );
}

/// A call is bounded: where a listener takes the connection and never answers, the call ends at the transport's bound, and is `away`.
///
/// Scenario: the client, with a bound of 200 ms, reads a card from a listener that takes connections and never answers.
///
/// Expected behavior:
/// - the call is `away`, for the reason `late`, and says the seconds of its bound, with the fix to read the card again;
/// - it ends, at a bound far under the runner's limit, which ends a call that no bound would end, and fails it.
#[test]
fn a_call_is_bounded_where_a_listener_never_answers() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", silent.local_addr().unwrap());

    let stop = Client::new(&bounded(&address, Duration::from_millis(200)))
        .card("ABC-1")
        .unwrap_err();

    assert_eq!(
        said(&stop),
        json!({
            "error": {
                "code": "away",
                "class": "transient",
                "message": format!("The server at `{address}` did not answer in 0.2 seconds."),
                "retryable": true,
                "reason": "late",
            },
            "fix": "Read the card again once the server answers.",
        })
    );
    drop(silent);
}
