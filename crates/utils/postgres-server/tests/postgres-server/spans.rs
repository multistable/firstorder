// SPDX-License-Identifier: Apache-2.0
//! The fetch of an archive, the crate's one call outward, is one span, named and with its fields named as OpenTelemetry's semantic conventions name those of a client of HTTP: read as the lines that a logger like the program's writes.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use firstorder_postgres_server::{Answer, Archive, TestCache, TestHost};
use serde_json::{Value, json};
use tracing::Level;
use tracing::subscriber::with_default;
use tracing_subscriber::fmt::format::FmtSpan;

use crate::given::{KEPT, NAME, archive};

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Asks for `archive` into `cache`, and returns whether it was unpacked, and each line that was written meanwhile, at every level: one for each span as it closes, without its times.
fn unpacked(archive: &Archive, cache: &TestCache) -> (bool, Vec<Value>) {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .without_time()
        .with_target(false)
        .with_max_level(Level::TRACE)
        .with_span_events(FmtSpan::CLOSE)
        .with_span_list(false)
        .with_writer(move || writer.clone())
        .finish();
    let unpacked = with_default(logger, || archive.unpacked(cache.path()).is_ok());
    let written = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let lines = written.lines().map(serde_json::from_str);
    (unpacked, lines.collect::<Result<_, _>>().unwrap())
}

/// Returns the line of the span of a request to `host` at `port` that closed, with the fields `more` beside: the whole of it, so that nothing else, as a proxy's address, is in it.
fn closed(host: &str, port: u16, more: &[(&str, Value)]) -> Value {
    let mut span = json!({
        "name": "GET",
        "http.request.method": "GET",
        "server.address": host,
        "server.port": port,
    });
    for (name, value) in more {
        span[*name] = value.clone();
    }
    json!({"level": "DEBUG", "message": "close", "span": span})
}

/// Returns the port that the address of `archive` names.
fn port(archive: &Archive) -> u16 {
    let (_, after) = archive.address().rsplit_once(':').unwrap();
    after.split_once('/').unwrap().0.parse().unwrap()
}

/// Each fetch is one span, at `debug`, that says the host that was asked and how it answered, and an archive that the cache keeps opens none.
///
/// Scenario: a host that leads to another address of its own and gives the archive there; one that has no such archive; one that ends its answer halfway; and one that ends the connection with no answer; the archive is asked for once of each, into an empty cache; then one that has no answer, into a cache that keeps the archive.
///
/// Expected behavior:
/// - one span closes for each of the four, at `debug`, named by its method, with the method, the host, the port and what follows, and no other field;
/// - the first says the status 200, and no failure; the second 404, as its status and as its failure's type; the third 200, and `unreachable` as its failure's type; the fourth `unreachable`, and no status;
/// - the kept archive is unpacked, and no span closes.
#[test]
fn a_fetch_is_one_span_that_says_its_host_and_its_answer() {
    let (status, failed) = ("http.response.status_code", "error.type");
    for (answers, fetched, more) in [
        (
            vec![Answer::Elsewhere, Answer::Whole],
            true,
            vec![(status, json!(200))],
        ),
        (
            vec![Answer::Missing],
            false,
            vec![(status, json!(404)), (failed, json!("404"))],
        ),
        (
            vec![Answer::CutOff],
            false,
            vec![(status, json!(200)), (failed, json!("unreachable"))],
        ),
        (Vec::new(), false, vec![(failed, json!("unreachable"))]),
    ] {
        let host = TestHost::new(NAME, archive(), answers).unwrap();
        let pinned = host.archive();

        let answer = unpacked(&pinned, &TestCache::new().unwrap());

        let line = closed("127.0.0.1", port(&pinned), &more);
        assert_eq!(answer, (fetched, vec![line]));
    }

    let host = TestHost::new(NAME, archive(), Vec::new()).unwrap();
    let cache = TestCache::new().unwrap();
    cache.write(KEPT, &archive()).unwrap();
    assert_eq!(unpacked(&host.archive(), &cache), (true, Vec::new()));
}

/// The span of a fetch by a proxy names the archive's host, and nothing of the proxy, whose address holds a name and a password.
///
/// Scenario: an archive is asked for by a proxy that opens the way to its host, by one that refuses the name and the password, and by one that does not stand.
///
/// Expected behavior:
/// - one span closes for each, that names the archive's host and the port of its scheme; it says the status 200 for the first, and `unreachable` as the failure's type for the others;
/// - it holds no other field, and so no name, no password and no address of the proxy.
#[test]
fn a_fetch_by_a_proxy_is_a_span_that_says_nothing_of_the_proxy() {
    let host = TestHost::new(NAME, archive(), vec![Answer::Whole, Answer::NoWay]).unwrap();
    let by = host.archive_by_proxy("porter", "sesame").unwrap();
    let absent = host.archive_by_absent_proxy("porter", "sesame").unwrap();
    let line = |name, value| closed("archive.invalid", 80, &[(name, value)]);
    let unreachable = || line("error.type", json!("unreachable"));
    let asked = |archive| unpacked(archive, &TestCache::new().unwrap());

    assert_eq!(
        asked(&by),
        (true, vec![line("http.response.status_code", json!(200))])
    );
    assert_eq!(asked(&by), (false, vec![unreachable()]));
    assert_eq!(asked(&absent), (false, vec![unreachable()]));
}
