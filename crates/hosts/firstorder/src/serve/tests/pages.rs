// SPDX-License-Identifier: Apache-2.0
//! What the pages answer, served alone in the test's own process, which no caller could ask for: they need no database, so these tests hold with none, whatever bundle the build embeds.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::SocketAddr;

use ::pages::{FILES, File};
use tokio::net::TcpListener;

use super::{LOOPBACK, connected};
use crate::serve::pages;

/// The content policy that every page and file is sent with, as the program's own words of it say.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// Every page and every file is answered whole, with its own type and the headers that say how long it is kept and what a browser may do with it.
///
/// Scenario: the pages are served alone, on a port of the loopback; the index is asked for at an address with no word and at one with a word, and every other embedded file at its own path.
///
/// Expected behavior:
/// - each answer is 200, with the bytes of its file;
/// - its type is its ending's: HTML, CSS, JavaScript and Markdown in UTF-8, and a font;
/// - a file under `/assets/`, whose name is a digest of what it holds, is kept for a year; the index and the notices are asked for again each time;
/// - each carries the one content policy, says that its type is not to be guessed, and shares no window's handle with a page of another origin;
/// - no answer carries any other header, but for those of the connection, the length and the time.
#[tokio::test]
async fn each_page_and_file_is_answered_whole_with_its_headers() {
    let asked: Vec<(String, &File)> = FILES
        .iter()
        .flat_map(|file| match file.path {
            "index.html" => vec![("/".to_owned(), file), ("/pieces/one".to_owned(), file)],
            path => vec![(format!("/{path}"), file)],
        })
        .collect();
    let paths: Vec<String> = asked.iter().map(|(path, _)| path.clone()).collect();

    let answers = served(paths).await;

    assert_eq!(answers.len(), FILES.len() + 1);
    for ((path, file), (status, headers, body)) in asked.iter().zip(&answers) {
        let media_type = match path.rsplit_once('.').map(|(_, ending)| ending) {
            None => "text/html; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("js") => "text/javascript; charset=utf-8",
            Some("md") => "text/markdown; charset=utf-8",
            Some("ttf") => "font/ttf",
            Some(other) => panic!("a file of a kind that this test does not know: {other}"),
        };
        let kept = if path.starts_with("/assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        let owed = BTreeMap::from(
            [
                ("cache-control", kept),
                ("content-security-policy", POLICY),
                ("content-type", media_type),
                ("cross-origin-opener-policy", "same-origin"),
                ("x-content-type-options", "nosniff"),
            ]
            .map(|(name, value)| (name.to_owned(), value.to_owned())),
        );
        assert_eq!(*status, 200, "{path}");
        assert_eq!(headers, &owed, "{path}");
        assert!(body == file.bytes, "`{path}` is not its file's bytes");
    }
}

/// An answer: its status, its headers but for those of the connection, the length and the time, and its body.
type Answer = (u16, BTreeMap<String, String>, Vec<u8>);

/// Serves the pages alone, asks for each of `paths` in turn, and returns what each answers.
async fn served(paths: Vec<String>) -> Vec<Answer> {
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let listen = socket.local_addr().unwrap();
    let asking = tokio::task::spawn_blocking(move || {
        paths
            .iter()
            .map(|path| fetched(listen, path))
            .collect::<Vec<_>>()
    });
    tokio::select! {
        answers = asking => answers.unwrap(),
        ended = axum::serve(socket, pages::pages::<()>()) => panic!("the server ended: {ended:?}"),
    }
}

/// Asks for `path` of the server at `listen`, and returns its answer.
fn fetched(listen: SocketAddr, path: &str) -> Answer {
    let mut stream = connected(listen);
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let end = answer
        .windows(4)
        .position(|bytes| bytes == b"\r\n\r\n")
        .unwrap();
    let head = std::str::from_utf8(&answer[..end]).unwrap();
    let (first, rest) = head.split_once("\r\n").unwrap();
    let headers = rest
        .split("\r\n")
        .map(|line| line.split_once(": ").unwrap())
        .filter(|(name, _)| !["connection", "content-length", "date"].contains(name))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let status = first.split(' ').nth(1).unwrap().parse().unwrap();
    (status, headers, answer[end + 4..].to_vec())
}
