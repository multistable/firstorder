// SPDX-License-Identifier: Apache-2.0
//! An archive that is fetched by a proxy whose address holds a name and a password, which are said nowhere.

use std::sync::Mutex;

use firstorder_postgres_server::{Answer, Archive, TestCache, TestHost};
use log::{LevelFilter, Log, Metadata, Record};

use crate::given::{NAME, NOTHING, PROGRAM, TEXT, archive, one_byte_changed};

/// The name in the proxy's address.
const USER: &str = "porter";

/// The password in the proxy's address.
const WORD: &str = "sesame";

/// The two as a request to a proxy carries them: joined by a colon, in base64.
const CARRIED: &str = "cG9ydGVyOnNlc2FtZQ==";

/// Each line that a library has logged through the crate `log`, as the one for HTTP does, at any level.
static LINES: Lines = Lines(Mutex::new(Vec::new()));

/// A logger that keeps each line.
struct Lines(Mutex<Vec<String>>);

impl Log for Lines {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        self.0.lock().unwrap().push(record.args().to_string());
    }

    fn flush(&self) {}
}

/// Keeps each line that is logged from now on.
fn keep_lines() {
    // The tests of one process share a logger, and the first of them sets it.
    let _ = log::set_logger(&LINES);
    log::set_max_level(LevelFilter::Trace);
}

/// Checks that some line was kept, and that none says the name or the password.
fn assert_no_line_says_them() {
    let lines = LINES.0.lock().unwrap();
    assert!(!lines.is_empty());
    for line in lines.iter() {
        assert_says_neither(line);
    }
}

/// Checks that `text` holds neither the name nor the password, as they are or as a request carries them.
fn assert_says_neither(text: &str) {
    for word in [USER, WORD, CARRIED] {
        assert!(!text.contains(word), "{text}");
    }
}

/// Fetches `archive` into an empty cache, and checks that the refusal is `said` after the sentence that opens it, that it says neither the name nor the password however it is printed, and that the cache is left empty.
fn check_refusal(archive: &Archive, said: &str) {
    let cache = TestCache::new().unwrap();

    let refused = archive.unpacked(cache.path()).unwrap_err();

    assert_says_neither(&refused.to_string());
    assert_says_neither(&format!("{refused:?}"));
    assert!(refused.to_string().ends_with(said), "{refused}");
    assert_eq!(cache.names().unwrap(), NOTHING, "{refused}");
}

/// An archive is fetched by a proxy, and neither the name nor the password of the proxy's address is logged.
///
/// Scenario: for a proxy of HTTP and for one of SOCKS, an empty cache; the proxy opens the way to the archive's host, which nobody else reaches, and through it the archive whole.
///
/// Expected behavior:
/// - the archive is unpacked, after one request to the proxy;
/// - no line that a library logged says the name or the password.
#[test]
fn an_archive_is_fetched_by_a_proxy() {
    keep_lines();
    for by in [TestHost::archive_by_proxy, TestHost::archive_by_socks_proxy] {
        let cache = TestCache::new().unwrap();
        let host = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();

        let pinned = by(&host, USER, WORD).unwrap();
        pinned.unpacked(cache.path()).unwrap();

        assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes(), "{pinned:?}");
        assert_eq!(host.asked(), 1, "{pinned:?}");
    }
    assert_no_line_says_them();
}

/// A proxy of SOCKS is never gone round: where it does not answer, the archive's host is not asked in its place.
///
/// Scenario: an empty cache; a host that stands; its archive, asked for as the maker's is, over HTTPS alone, by a proxy of SOCKS that does not stand.
///
/// Expected behavior:
/// - the host is never asked;
/// - the refusal says that the connection was refused.
#[test]
fn a_proxy_of_socks_is_never_gone_round() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), Vec::new()).unwrap();
    let pinned = host.archive_behind_absent_socks_proxy(USER, WORD).unwrap();

    let refused = pinned.unpacked(cache.path()).unwrap_err().to_string();

    assert_eq!(host.asked(), 0, "{refused}");
    assert_eq!(
        refused,
        format!(
            "The archive of Postgres at `{}` was not fetched: the connection failed (connection refused).",
            pinned.address()
        )
    );
}

/// A fetch by a proxy that fails says neither the name nor the password of the proxy's address, whichever way it fails.
///
/// Scenario: a fetch by a proxy that refuses the name and the password, or that ends the connection with no answer; by one that opens the way to a host that answers with noise, to one that has no such archive, to one that ends its answer halfway, with and without a word of its size, to one that leads on without an end, and to one that gives the archive with one byte changed; by one that opens the way to noise where HTTPS is asked for; by one that does not stand; and by one of SOCKS that opens no way.
///
/// Expected behavior:
/// - each is refused in this crate's own words, but that the test leaves open how a machine names a connection that ended with no answer;
/// - no refusal, in its sentence or in its fields, and no line that a library logged says the name or the password;
/// - each cache is left empty.
#[test]
fn a_failed_fetch_never_says_the_proxys_name_or_password() {
    keep_lines();
    let size = archive().len();
    let led_on = std::iter::repeat_with(|| Answer::Elsewhere).take(11);
    for (answers, said) in [
        (
            vec![Answer::NoWay],
            "was not fetched: the proxy that the environment names opened no way to it.".to_owned(),
        ),
        (
            vec![Answer::Noise],
            "was not fetched: what answered does not speak HTTP as a host does.".to_owned(),
        ),
        (Vec::new(), ".".to_owned()),
        (
            vec![Answer::Missing],
            "was not fetched: it was answered with the status 404.".to_owned(),
        ),
        (
            vec![Answer::CutOff],
            "was not fetched: the connection failed (unexpected end of file).".to_owned(),
        ),
        (
            vec![Answer::CutOffUnsaid],
            format!("gave was refused: it is not the {size} bytes that this program pins."),
        ),
        (
            led_on.collect(),
            "was not fetched: its host led from address to address without an end.".to_owned(),
        ),
    ] {
        let host = TestHost::new(NAME, archive(), answers).unwrap();
        check_refusal(&host.archive_by_proxy(USER, WORD).unwrap(), &said);
    }

    let changed = vec![Answer::Instead(one_byte_changed(archive()))];
    let host = TestHost::new(NAME, archive(), changed).unwrap();
    let another = format!("and this program pins `{}`.", host.archive().digest());
    check_refusal(&host.archive_by_proxy(USER, WORD).unwrap(), &another);

    let host = TestHost::new(NAME, archive(), vec![Answer::Noise]).unwrap();
    check_refusal(
        &host.archive_over_https_by_proxy(USER, WORD).unwrap(),
        "was not fetched: what answered does not speak HTTPS, or showed a certificate that this machine does not trust.",
    );
    check_refusal(
        &host.archive_by_absent_proxy(USER, WORD).unwrap(),
        "was not fetched: the connection failed (connection refused).",
    );
    let host = TestHost::new(NAME, archive(), vec![Answer::NoWay]).unwrap();
    check_refusal(
        &host.archive_by_socks_proxy(USER, WORD).unwrap(),
        "was not fetched: no connection was made, as where the name of its host, or of the proxy that the environment names, is not found, or where that proxy opens no way to it.",
    );
    assert_no_line_says_them();
}
