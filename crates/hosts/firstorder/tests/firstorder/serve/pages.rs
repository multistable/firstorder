// SPDX-License-Identifier: Apache-2.0
//! The program's pages, as the built program answers them: alike to every caller, with or without its database, and at no other address. Which headers each carries is held beside the router, in `src/serve/tests/pages.rs`.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use pages::{FILES, File};
use serde_json::json;

use super::{LOCAL, fresh};
use crate::calls::{
    BETA, COMMITTED, ENDPOINTS, beta, by, ended_token, http, made_up, pairs, request, served,
    serving,
};
use crate::organisations::migrated;
use crate::policy::folder;
use crate::running::WAIT;
use crate::schema::admitted;

/// An address of each page of the app, a word in the place of each name that an address holds.
const PAGES: [&str; 7] = [
    "/",
    "/projects",
    "/projects/one",
    "/plans/one",
    "/pieces/one",
    "/settings",
    "/sign-in",
];

/// Asks for `path` of the server at `listen`, showing `token` where there is one, and returns the head of the answer, but for the line that says when it was sent, and its body.
fn fetched(listen: SocketAddr, path: &str, token: Option<&str>) -> (String, Vec<u8>) {
    let shown = token.map_or_default(|token| by(token, None));
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    let asked = request("GET", path, &pairs(&shown), "");
    stream.write_all(asked.as_bytes()).unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let end = answer
        .windows(4)
        .position(|bytes| bytes == b"\r\n\r\n")
        .unwrap();
    let head = std::str::from_utf8(&answer[..end])
        .unwrap()
        .split_inclusive("\r\n")
        .filter(|line| !line.starts_with("date: "))
        .collect();
    (head, answer[end + 4..].to_vec())
}

/// A page answers every caller alike, whatever token they show or none, and though the database is gone, so that it tells nobody whether a token is kept, nor anything of an organisation.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; a token of `local` that has ended is kept, and the organisation `beta` is made, with a live token of its own; each address of [`PAGES`], and the path of each embedded file but the index, is asked for with no token, then with `local`'s live token, the ended one, `beta`'s, one of `local` and one of an organisation that there is none of that the program does not keep, and a text that is no token of ours; then the test database is removed, and each is asked for again with no token and with the live one.
///
/// Expected behavior:
/// - with no token, each answers 200: at an address of a page the index, whole, and at a file's path that file, whole;
/// - every other answer is the same, in every byte of its head and its body but the time at which it was sent.
#[tokio::test]
async fn a_page_answers_every_caller_alike_and_asks_no_database() {
    let test = fresh().await;
    let policy = folder("pages alike", "OPS", "grace@example.com");
    let server = served(&test, &policy, "pages alike", &[]);
    let listen = server.listen;
    let shown = [
        server.token.clone(),
        ended_token(&test).await,
        beta(&test, &policy).await,
        made_up(LOCAL),
        made_up("gamma"),
        "no-token".to_owned(),
    ];
    let (index, others): (Vec<&File>, Vec<&File>) =
        FILES.iter().partition(|file| file.path == "index.html");
    let mut owed: Vec<(String, &[u8])> = PAGES
        .iter()
        .map(|page| ((*page).to_owned(), index[0].bytes))
        .collect();
    owed.extend(
        others
            .iter()
            .map(|file| (format!("/{}", file.path), file.bytes)),
    );
    let all = |token: Option<&str>| -> Vec<(String, Vec<u8>)> {
        owed.iter()
            .map(|(path, _)| fetched(listen, path, token))
            .collect()
    };

    let unsigned = all(None);
    let signed = shown.each_ref().map(|token| all(Some(token)));
    test.remove().await.unwrap();
    let gone = [None, Some(shown[0].as_str())].map(all);
    drop(server);

    for ((path, bytes), (head, body)) in owed.iter().zip(&unsigned) {
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{path}: {head}");
        assert!(body == bytes, "`{path}` is not its file's bytes");
    }
    for (caller, answers) in signed.iter().chain(&gone).enumerate() {
        assert!(answers == &unsigned, "the caller {caller} is told apart");
    }
}

/// A page, a file and the program's health are each read by `GET`, and asked for by another method each is refused as an address that no endpoint holds is, with the endpoints to use, and never by an answer with no envelope.
///
/// Scenario: the program serves on a test database of its tables that holds no organisation; the path of the first page of [`PAGES`], the two of the program's health and that of each embedded file but the index, of which a build with no bundle holds none, are each asked for by `GET`, and then sent a `POST`, all with no token.
///
/// Expected behavior:
/// - each is answered 200 by `GET`;
/// - each is 422 `bad_request` by `POST`, in an envelope that the contract admits, that no endpoint answers it, by its method and its path, with a fix that names each address of the table.
#[tokio::test]
async fn a_page_a_file_and_the_health_refuse_another_method_as_an_endpoint_does() {
    let test = fresh().await;
    migrated(&test);
    let (running, listen) = serving(&test, &[]);
    let files = FILES
        .iter()
        .filter(|file| file.path != "index.html")
        .map(|file| format!("/{}", file.path));
    let paths: Vec<String> = [PAGES[0], "/healthz", "/readyz"]
        .map(str::to_owned)
        .into_iter()
        .chain(files)
        .collect();

    let read: Vec<String> = paths
        .iter()
        .map(|path| fetched(listen, path, None).0)
        .collect();
    let sent: Vec<_> = paths
        .iter()
        .map(|path| http(listen, "POST", path, &[], ""))
        .collect();
    drop(running);
    test.remove().await.unwrap();

    for ((path, head), (status, answer)) in paths.iter().zip(&read).zip(&sent) {
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{path}: {head}");
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert_eq!(
            (*status, &answer["error"]["message"], &answer["fix"]),
            (
                422,
                &json!(format!("No endpoint answers `POST {path}`.")),
                &json!(ENDPOINTS)
            )
        );
        assert_eq!(answer["error"]["code"], "bad_request");
    }
}

/// An address that is no page's and no file's is refused as any address that no endpoint holds, with the endpoints to use, and is never answered with the index: an app that asked for a file of an older build would read a page as a script.
///
/// Scenario: the program serves on a test database of its tables that holds no organisation; it is asked, with no token, for an address that the app's table does not hold, the index by its own name, the folder of the files, a file that there is none of, a page's address with a slash after it and with a word too many, and an address of `beta` that no endpoint holds.
///
/// Expected behavior:
/// - each is 422 `bad_request`, in an envelope that the contract admits, that no endpoint answers it, by its method and its path.
#[tokio::test]
async fn an_address_of_no_page_is_refused_as_before() {
    let test = fresh().await;
    migrated(&test);
    let (running, listen) = serving(&test, &[]);
    let paths = [
        "/nowhere".to_owned(),
        "/index.html".to_owned(),
        "/assets".to_owned(),
        "/assets/index-older.js".to_owned(),
        "/projects/".to_owned(),
        "/pieces/one/two".to_owned(),
        format!("/v1/orgs/{BETA}/pages"),
    ];

    let answers = paths
        .each_ref()
        .map(|path| http(listen, "GET", path, &[], ""));
    drop(running);
    test.remove().await.unwrap();

    for (path, (status, answer)) in paths.iter().zip(&answers) {
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert_eq!(
            (
                *status,
                &answer["error"]["code"],
                &answer["error"]["message"]
            ),
            (
                422,
                &json!("bad_request"),
                &json!(format!("No endpoint answers `GET {path}`."))
            )
        );
    }
}
