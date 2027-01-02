// SPDX-License-Identifier: Apache-2.0
//! The built program's card commands, against a listener of the test's own: where it finds the server and the token, and that it prints no byte of the token. No served program is started here. Beneath them, in `http` and `tls`, the transport that carries their calls; in `served`, `itself`, `words`, `marks`, `asks` and `split`, the commands against a served program; in `shown`, what one tells of a card beside the card; in `hidden`, a card that its caller may not see; in `turns`, a command that a turn runs, by the token of its attempt; and in `smoke`, a card's walk over a served program.

#[cfg(test)]
mod asks;
#[cfg(test)]
mod hidden;
#[cfg(test)]
pub(crate) mod http;
#[cfg(test)]
mod itself;
#[cfg(test)]
mod marks;
#[cfg(test)]
mod offers;
#[cfg(test)]
pub(crate) mod served;
#[cfg(test)]
mod shown;
#[cfg(test)]
mod smoke;
#[cfg(test)]
mod split;
#[cfg(test)]
pub(crate) mod tls;
#[cfg(test)]
mod turns;
#[cfg(test)]
mod words;

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::net::TcpListener;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Output;

use self::http::Canned;
use self::tls::vouched_for;
use crate::running::{Running, line, program};

/// The token that these tests hand the program, which no byte of what it prints may hold.
const TOKEN: &str = "fo_laptop_acme_c4rdsecretxxxx";

/// Returns a new folder of its own under the system's folder of temporary files, as the home of the test named `test`.
fn home(test: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("firstorder-cards-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    home
}

/// Runs the program with `words`, with `home` as its home and no other folder of settings, no list of addresses that no proxy serves, and with `url` and `token` as its variables where they are given.
fn run(words: &[&str], home: &PathBuf, url: Option<&str>, token: Option<&str>) -> Output {
    run_with(words, home, url, token, &[])
}

/// Runs the program as [`run`] does, with the variables of `more` besides.
fn run_with(
    words: &[&str],
    home: &PathBuf,
    url: Option<&str>,
    token: Option<&str>,
    more: &[(&str, &str)],
) -> Output {
    let mut command = program(words);
    command.envs(more.iter().copied()).env("HOME", home);
    if let Some(url) = url {
        command.env("FIRSTORDER_URL", url);
    }
    if let Some(token) = token {
        command.env("FIRSTORDER_TOKEN", token);
    }
    Running::spawn(&mut command).output()
}

/// No byte of the token is printed, on the output or on standard error, whatever the call meets: not in the command's arguments, its refusal, its details or its fix.
///
/// Scenario: `card show` and `card move` run with the token in the environment, against an address where nothing listens, listeners that answer 400 and 502, an address that is no address, and a listener that refuses the call with `not_signed_in`; and `card move` with a key that is none.
///
/// Expected behavior:
/// - each prints a refusal, with the code that its case gives, and holds no byte of the token on either stream.
#[test]
fn no_byte_of_the_token_is_printed() {
    let home = home("token");
    let gone = TcpListener::bind("127.0.0.1:0").unwrap();
    let nowhere = format!("http://{}", gone.local_addr().unwrap());
    drop(gone);
    let refused = concat!(
        "{\"ok\":false,\"command\":\"card\",\"error\":{\"code\":\"not_signed_in\",\"class\":\"unauthenticated\",",
        "\"message\":\"No live token of ours.\",\"retryable\":false},\"fix\":\"Sign in.\",\"next_actions\":[]}"
    );
    let canned = |status: &str, body: &str| {
        let written = format!(
            "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        Canned::answering(Box::leak(written.into_bytes().into_boxed_slice()))
    };
    let bad = canned("400 Bad Request", "");
    let gateway = canned("502 Bad Gateway", "<html>Bad gateway</html>");
    let unsigned = canned("401 Unauthorized", refused);
    let show = ["card", "show", "ABC-1"];
    let moving = ["card", "move", "ABC-1", "working"];
    let cases = [
        (&show[..], nowhere.clone(), "away"),
        (&moving[..], nowhere.clone(), "away"),
        (&show[..], bad.address.clone(), "usage"),
        (&show[..], gateway.address.clone(), "away"),
        (&show[..], "http://no address".to_owned(), "usage"),
        (&show[..], unsigned.address.clone(), "not_signed_in"),
        (
            &["card", "move", "ABC-1", "working", "--key", "café"][..],
            nowhere,
            "bad_key",
        ),
    ];

    for (words, url, code) in cases {
        let output = run(words, &home, Some(&url), Some(TOKEN));

        let both = [output.stdout.as_slice(), output.stderr.as_slice()].concat();
        let shown = String::from_utf8_lossy(&both);
        assert!(!shown.contains(TOKEN), "{words:?} {url}: {shown}");
        assert!(!shown.contains("c4rdsecret"), "{words:?} {url}: {shown}");
        assert_eq!(
            line(&output).unwrap()["error"]["code"],
            code,
            "{words:?} {url}: {shown}"
        );
    }
    for listener in [bad, gateway, unsigned] {
        listener.asked();
    }
    fs::remove_dir_all(&home).unwrap();
}

/// The address and the token come both from the environment or both from the credentials file: an address in the environment goes with no token that only the file holds, and with none at all no call is made.
///
/// Scenario: a credentials file of its owner alone names another address and a token; `card show` runs with `FIRSTORDER_URL` naming a listener and no `FIRSTORDER_TOKEN`; then with neither variable, and the file naming a listener.
///
/// Expected behavior:
/// - the first is refused `not_signed_in`, and its listener is never called, so the file's token goes nowhere;
/// - the second request carries the file's token.
#[test]
fn an_address_from_the_environment_goes_with_no_token_from_the_file() {
    let home = home("one-place");
    let folder = home.join(".config").join("firstorder");
    fs::create_dir_all(&folder).unwrap();
    let write = |url: &str| {
        let path = folder.join("credentials.toml");
        let _ = fs::remove_file(&path);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        file.write_all(format!("url = \"{url}\"\ntoken = \"{TOKEN}\"\n").as_bytes())
            .unwrap();
    };
    let page = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}";

    let unasked = TcpListener::bind("127.0.0.1:0").unwrap();
    unasked.set_nonblocking(true).unwrap();
    let address = format!("http://{}", unasked.local_addr().unwrap());
    write("http://127.0.0.1:1");
    let output = run(&["card", "show", "ABC-1"], &home, Some(&address), None);

    assert_eq!(line(&output).unwrap()["error"]["code"], "not_signed_in");
    let called = unasked.accept().map(|_| ()).map_err(|error| error.kind());
    assert_eq!(called, Err(ErrorKind::WouldBlock));

    let listener = Canned::answering(page);
    write(&listener.address);
    run(&["card", "show", "ABC-1"], &home, None, None);
    let asked = listener.asked();

    assert!(
        asked.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
        "{asked}"
    );
    fs::remove_dir_all(&home).unwrap();
}

/// The program takes no proxy from the environment: a call goes to the server's address alone, over plain HTTP and over TLS, whatever the variables of a proxy name.
///
/// Scenario: `card show` runs with `FIRSTORDER_URL` naming a listener on plain HTTP, and then one that speaks TLS, whose authority `SSL_CERT_FILE` names; and each time with `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY`, `http_proxy`, `ALL_PROXY` and `all_proxy` naming a second listener, with no `NO_PROXY`.
///
/// Expected behavior:
/// - the second listener hears nothing;
/// - the first is asked for the card.
#[test]
fn no_proxy_is_taken_from_the_environment() {
    let home = home("proxy");
    let page = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}";
    let (over_tls, authority) = vouched_for(page);
    let file = home.join("authority.pem");
    fs::write(&file, authority).unwrap();

    for listener in [Canned::answering(page), over_tls] {
        let proxy = Canned::answering(b"HTTP/1.1 502 Bad Gateway\r\ncontent-length: 0\r\n\r\n");
        let mut variables = vec![("SSL_CERT_FILE", file.to_str().unwrap())];
        for name in [
            "HTTPS_PROXY",
            "https_proxy",
            "HTTP_PROXY",
            "http_proxy",
            "ALL_PROXY",
            "all_proxy",
        ] {
            variables.push((name, &proxy.address));
        }

        run_with(
            &["card", "show", "ABC-1"],
            &home,
            Some(&listener.address),
            Some(TOKEN),
            &variables,
        );

        assert_eq!(proxy.heard(), "");
        let asked = listener.asked();
        assert!(
            asked.starts_with("get /v1/orgs/acme/cards/abc-1 http/1.1\r\n"),
            "{asked}"
        );
    }
    fs::remove_dir_all(&home).unwrap();
}
