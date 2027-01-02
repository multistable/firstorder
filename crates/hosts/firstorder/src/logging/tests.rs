// SPDX-License-Identifier: Apache-2.0
//! The one logger as the program sets it up, over a writer of the test's own: what its filter admits, the log lines of what the engine tells, and that of a panic.

mod performed;
mod taken;

use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt as _;
use std::process::Command;
use std::str::FromStr;

use board_application::Failure;
use flow_application::{ArrivalNumber, EffectId, EffectKey, Failing};
use flow_processes::{NotAdvanced, NotPerformed, NotTaken, Told};
use landing_application::Failed;
use serde_json::{Value, json};
use tracing::Level;
use wire::Saying;
use wire::board::CardId;

use super::{filter, set_up, subscriber, told};
use crate::captured::Captured;
use crate::logged::{ENGINE, engine, logged, ours};

/// Returns each log line that `captured` holds, as [`logged`] reads it.
fn read(captured: &Captured) -> Vec<Value> {
    captured.lines().iter().map(|line| logged(line)).collect()
}

/// Hands each of `told` to the engine's log lines under the program's logger, filtered by its default, and returns what each answered and each log line that it wrote, as [`logged`] reads it.
fn written(told_each: &[Told]) -> (Vec<Option<Saying>>, Vec<Value>) {
    written_at(None, told_each)
}

/// Does as [`written`] does, under the logger filtered as `given` says, or by its default where it says nothing.
fn written_at(given: Option<&str>, told_each: &[Told]) -> (Vec<Option<Saying>>, Vec<Value>) {
    let captured = Captured::by(|kept| subscriber(filter(given.map(OsString::from)).0, kept));
    let answered = told_each.iter().map(told).collect();
    (answered, read(&captured))
}

/// Opens a span at `debug` under the program's logger, filtered as `given` says, records a status on it, enters and leaves it, and closes it; and returns each line that the logger wrote, as [`logged`] reads it.
fn spanned(given: Option<&str>) -> Vec<Value> {
    let captured = Captured::by(|kept| subscriber(filter(given.map(OsString::from)).0, kept));
    let span = tracing::debug_span!(
        "GET /pulls",
        "http.response.status_code" = tracing::field::Empty
    );
    span.in_scope(|| span.record("http.response.status_code", 200_u16));
    drop(span);
    read(&captured)
}

/// A span is written as one line when it closes, with its name, the fields that it recorded and how long it lived, where the filter admits its target at its level, and never at the default.
///
/// Scenario: a span of this module, at `debug`, is opened, given a status, entered, left and closed under the program's logger: once with no value of its variable, and once with `firstorder::logging::tests=debug`.
///
/// Expected behavior:
/// - at the default, the logger writes nothing;
/// - at `debug` for the span's target, it writes one line, of the program's own target: at `DEBUG`, `message` `close`, the span's name and its status under `span`, no enclosing span, and `time.busy` and `time.idle`, each a text.
#[test]
fn a_span_is_one_line_when_it_closes_where_the_filter_admits_it() {
    let default = spanned(None);
    let mut asked = spanned(Some("firstorder::logging::tests=debug"));

    assert_eq!(default, Vec::<Value>::new());
    let [line] = asked.as_mut_slice() else {
        panic!("one line: {asked:?}");
    };
    assert!(ours(line), "{line}");
    let fields = line.as_object_mut().unwrap();
    for time in ["time.busy", "time.idle"] {
        assert!(
            fields.remove(time).is_some_and(|it| it.is_string()),
            "{time}"
        );
    }
    assert_eq!(
        *line,
        json!({
            "level": "DEBUG",
            "message": "close",
            "target": "firstorder::logging::tests",
            "span": {"http.response.status_code": 200, "name": "GET /pulls"},
            "spans": [],
        })
    );
}

/// The variable that makes a process of these tests the one that panics, and gives the value by which it sets up its logger.
const PANICS: &str = "FIRSTORDER_TEST_PANICS";

/// The line of this file on which [`panics`] panics.
const PLANTED: u32 = line!() + 4;

/// Panics, with a message of marked words.
fn panics() {
    panic!("{}", ["Tapir", "words"].concat());
}

/// Runs the test `test` of this program alone, in a process of its own whose environment gives [`PANICS`] the value `given`, and returns what that process wrote on its standard error; it fails the test where the process fails.
fn erred(test: &str, given: &str) -> String {
    let ran = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(PANICS, given)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    String::from_utf8(ran.stderr).unwrap()
}

/// A panic is one log line, with its event and its place, whether something catches it or not, and its message reaches neither the line nor standard error, which holds nothing beside.
///
/// Scenario: the test runs itself again in a process of its own, which sets up the program's logger on its standard error as `main` does, panics with marked words where it catches the panic, and panics so again on a thread that nothing catches it on; once with the empty value of the logger's variable, once with `error` and once with `off`.
///
/// Expected behavior:
/// - with the empty value, the default, and with `error`, its standard error is two log lines, one for each panic, and nothing else: each at `error`, of the program's own target, `program.panicked`, with this file and the line that panics, and no other field;
/// - with `off`, its standard error is empty;
/// - each time, the marked words are nowhere in it.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the process that panics hands its logger standard error, as `main` does, so that what the language prints there is read too"
)]
fn a_panic_is_one_log_line_and_its_words_are_nowhere() {
    if let Some(given) = std::env::var_os(PANICS) {
        set_up(Some(given), io::stderr);
        assert!(std::panic::catch_unwind(panics).is_err());
        assert!(std::thread::spawn(panics).join().is_err());
        return;
    }
    let test = "logging::tests::a_panic_is_one_log_line_and_its_words_are_nowhere";
    let line = json!({
        "level": "ERROR",
        "event": "program.panicked",
        "file": file!(),
        "line": PLANTED,
        "target": "firstorder::logging",
    });

    let [default, error, off] = ["", "error", "off"].map(|given| erred(test, given));

    for written in [&default, &error] {
        assert!(!written.contains("Tapirwords"), "{written}");
        let lines: Vec<Value> = written.lines().map(logged).collect();
        assert_eq!(lines, [line.clone(), line.clone()]);
    }
    assert_eq!(off, "");
}

/// The organisation of the engine's log lines in these tests.
const ORG: &str = "acme";

/// The card of the engine's log lines in these tests.
const CARD: &str = "00000000-0000-0000-0000-000000000001";

/// The effect of the engine's log lines in these tests, by its id as a line writes it: that of [`effect`].
const EFFECT: &str = "01942f3b-0000-7000-8000-0000000000ef";

/// Returns the id of the effect of the engine's log lines in these tests, as the engine holds it.
const fn effect() -> EffectId {
    EffectId::numbered(0x0194_2f3b_0000_7000_8000_0000_0000_00ef)
}

/// The engine's log line names a failure by its event and its code, and an organisation and a card each by its id, and nothing of what a store said; standing by is no log line, and is what the program says instead.
///
/// Scenario: the engine's loop tells that its beat met the board's store lost, that an organisation's portion met it lost, that the advance of a card there met the flow's store busy, whose keeping found the lease another's, that its lease was not given back since the flow's store was lost, and that it stands by.
///
/// Expected behavior:
/// - the first four are a log line each at `warn` of the program's own target: `engine.beat` that `failed` with the failure's code; `engine.portion` that `failed` with the organisation's id, as `org`, and the code; `engine.advance` that `failed` with both ids and the code; and `engine.give_back` that `failed` with the code;
/// - standing by writes no log line, and answers the saying that the engine stands by.
#[test]
fn the_engines_line_names_the_failures_code_alone() {
    let card = CardId::from_str(CARD).unwrap();
    let told = [
        Told::Failed(flow_application::Failure::Board(Failure::Lost)),
        Told::NotWorked {
            organisation: ORG.parse().unwrap(),
            failure: flow_application::Failure::Board(Failure::Lost),
        },
        Told::NotAdvanced {
            organisation: ORG.parse().unwrap(),
            card,
            why: busy(Ok(Failing::Superseded)),
        },
        Told::NotGivenBack(flow_application::Failure::Flow(flow_ports::Failure::Lost)),
        Told::StandsBy,
    ];

    let (answered, lines) = written(&told);

    assert_eq!(answered, [None, None, None, None, Some(Saying::StandingBy)]);
    assert_eq!(
        lines,
        [
            engine("engine.beat", None, None, "board_lost"),
            engine("engine.portion", Some(ORG), None, "board_lost"),
            engine("engine.advance", Some(ORG), Some(card), "flow_busy"),
            engine("engine.give_back", None, None, "flow_lost"),
        ]
    );
}

/// Returns that a card was not advanced since the flow's store was busy, and that keeping it answered `kept`.
fn busy(kept: Result<Failing, flow_application::Failure>) -> NotAdvanced {
    NotAdvanced {
        failure: flow_application::Failure::Flow(flow_ports::Failure::Busy),
        kept,
    }
}

/// The engine's log line of a card not advanced says since when the card has failed, as an answer writes a time, or, where that was not kept, the code of the failure to keep it.
///
/// Scenario: the engine's loop tells twice that the advance of a card met the flow's store busy: once kept as failing since the start of 2027, and once not kept, since the board's store was lost.
///
/// Expected behavior:
/// - the first is one log line, `engine.advance` that `failed`, with both ids and the code `flow_busy`, and `failing_since`, `2027-01-01T00:00:00Z`;
/// - the second is that line with no `failing_since`, and `unkept`, `board_lost`, and nothing else.
#[test]
fn a_failing_cards_line_says_since_when_or_why_that_was_not_kept() {
    let card = CardId::from_str(CARD).unwrap();
    let since = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    let lost = flow_application::Failure::Board(Failure::Lost);
    let told = [Ok(Failing::Since(since)), Err(lost)].map(|kept| Told::NotAdvanced {
        organisation: ORG.parse().unwrap(),
        card,
        why: busy(kept),
    });

    let (_, lines) = written(&told);

    let said = |field: &str, value: &str| {
        let mut line = engine("engine.advance", Some(ORG), Some(card), "flow_busy");
        line[field] = json!(value);
        line
    };
    assert_eq!(
        lines,
        [
            said("failing_since", "2027-01-01T00:00:00Z"),
            said("unkept", "board_lost"),
        ]
    );
}

/// A card that the engine passed over is one log line at `info`, which names the organisation and the card each by its id, and no failure; the default writes none.
///
/// Scenario: the engine's loop tells that it passed over a card, once under the logger's default and once where its variable asks for `info`.
///
/// Expected behavior:
/// - at the default, nothing is written;
/// - at `info`, one log line at `info` of the program's own target: `engine.advance`, whose outcome is `passed_over`, with both ids, no code and nothing else;
/// - neither is anything that the program says to its caller.
#[test]
fn a_card_passed_over_is_one_line_that_names_no_failure() {
    let told = [Told::PassedOver {
        organisation: ORG.parse().unwrap(),
        card: CardId::from_str(CARD).unwrap(),
    }];

    let default = written(&told);
    let asked = written_at(Some("info"), &told);

    assert_eq!(default, (vec![None], vec![]));
    let line = json!({
        "level": "INFO",
        "event": "engine.advance",
        "outcome": "passed_over",
        "org": ORG,
        "card": CARD,
        "target": ENGINE,
    });
    assert_eq!(asked, (vec![None], vec![line]));
}

/// An arrival that is not taken is one log line at `warn`, which names its organisation by its id: by the failure's code where the taking failed, and by the arrival's number where its kind is not known or its card holds a newer program's line.
///
/// Scenario: the engine's loop tells that the taking of an organisation's next arrival met the board's store lost, that its arrival 7 is of a kind that the program does not know, and that the card of its arrival 7 holds a newer program's line.
///
/// Expected behavior:
/// - each is `engine.take` of the program's own target: the first `failed`, with the code `board_lost`; the second `unknown_kind` and the third `newer_line`, each with the arrival's number; and nothing else;
/// - none is anything that the program says to its caller.
#[test]
fn an_arrival_not_taken_is_one_line_with_the_code_or_the_number() {
    let seventh = ArrivalNumber::new(7).unwrap();
    let told = [
        taken::failed(flow_application::Failure::Board(Failure::Lost), None),
        NotTaken::UnknownKind(seventh),
        NotTaken::NewerLine(seventh),
    ]
    .map(|why| Told::NotTaken {
        organisation: ORG.parse().unwrap(),
        why,
    });

    let (answered, lines) = written(&told);

    let numbered = |outcome: &str| {
        json!({
            "level": "WARN", "target": ENGINE,
            "event": "engine.take", "outcome": outcome,
            "org": ORG, "arrival": 7,
        })
    };
    assert_eq!(answered, [None, None, None]);
    assert_eq!(
        lines,
        [
            engine("engine.take", Some(ORG), None, "board_lost"),
            numbered("unknown_kind"),
            numbered("newer_line"),
        ]
    );
}

/// An arrival that the engine set aside is one log line at `error`, which names its organisation by its id and the arrival by its number, since a person is to look at it.
///
/// Scenario: the engine's loop tells that it set aside the arrival 7 of an organisation.
///
/// Expected behavior:
/// - one log line at `error` of the program's own target: `engine.take`, whose outcome is `set_aside`, with both, no code and nothing else;
/// - it is nothing that the program says to its caller.
#[test]
fn an_arrival_set_aside_is_one_line_at_error_with_its_number() {
    let told = [Told::SetAside {
        organisation: ORG.parse().unwrap(),
        arrival: ArrivalNumber::new(7).unwrap(),
    }];

    let (answered, lines) = written(&told);

    let line = json!({
        "level": "ERROR", "target": ENGINE,
        "event": "engine.take", "outcome": "set_aside",
        "org": ORG, "arrival": 7,
    });
    assert_eq!((answered, lines), (vec![None], vec![line]));
}

/// The log line of a reading that the forge itself failed follows a failed beat's: it names the organisation, the card and the effect each by its id, the effect by its kind too and the failure by its code, and nothing that the forge said, nor the time that it named.
///
/// Scenario: the engine's loop tells that the forge failed the reading of a card's pulls, refused, limited until a time, unreachable and unreadable.
///
/// Expected behavior:
/// - a log line each at `warn`, `engine.read` that `failed`, of the organisation's id, the card's, the effect's with its kind, `read_pulls`, and the code `forge_refused`, `forge_limited`, `forge_unreachable` or `forge_unreadable`, and nothing else.
#[test]
fn a_failed_readings_line_names_the_card_the_effect_and_the_code_alone() {
    let card = CardId::from_str(CARD).unwrap();
    let until = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    let failed = [
        Failed::Refused,
        Failed::Limited { until },
        Failed::Unreachable,
        Failed::Unreadable,
    ];

    let (answered, lines) = written(&failed.map(|failed| Told::NotPerformed {
        organisation: ORG.parse().unwrap(),
        effect: effect(),
        key: EffectKey::ReadPulls(card),
        why: NotPerformed::NotRead(failed),
    }));

    let said = |code: &str| {
        let mut line = engine("engine.read", Some(ORG), Some(card), code);
        line["effect"] = json!(EFFECT);
        line["kind"] = json!("read_pulls");
        line
    };
    assert_eq!(answered, [None, None, None, None]);
    assert_eq!(
        lines,
        [
            said("forge_refused"),
            said("forge_limited"),
            said("forge_unreachable"),
            said("forge_unreadable"),
        ]
    );
}

/// With no value of its variable, the logger admits the program's own targets at `warn` and above, and no dependency's.
///
/// Scenario: the filter is read from no value, and asked of the program's own targets and of a dependency's, at each side of `warn`.
///
/// Expected behavior:
/// - it was not unread;
/// - it admits the host's and a context's lines at `warn` and `error`, and not at `info`;
/// - it admits no line of the database's driver, at `error` either.
#[test]
fn the_default_admits_the_programs_own_targets_at_warn() {
    let (read, unread) = filter(None);

    let admitted = [
        (ENGINE, Level::WARN),
        ("firstorder_flow_processes::run", Level::ERROR),
        ("firstorder", Level::INFO),
        ("sqlx::query", Level::ERROR),
    ]
    .map(|(target, level)| read.would_enable(target, &level));

    assert!(!unread);
    assert_eq!(admitted, [true, true, false, false]);
}

/// A value of the variable is read in the syntax of the filter of targets: a bare level for the program's own targets, and a level for one target.
///
/// Scenario: the filter is read from `info,sqlx=debug`, and from `firstorder=trace`, and asked of the program's targets and of the database's driver.
///
/// Expected behavior:
/// - neither was unread;
/// - the first admits the program's lines at `info` and not at `debug`, and the driver's at `debug`;
/// - the second admits the program's at `trace`, and none of the driver's.
#[test]
fn a_value_is_read_in_the_filters_own_syntax() {
    let (every, every_unread) = filter(Some(OsString::from("info,sqlx=debug")));
    let (ours, ours_unread) = filter(Some(OsString::from("firstorder=trace")));

    let admitted = [
        every.would_enable("firstorder", &Level::INFO),
        every.would_enable("firstorder", &Level::DEBUG),
        every.would_enable("sqlx::query", &Level::DEBUG),
        ours.would_enable("firstorder_board_api", &Level::TRACE),
        ours.would_enable("sqlx::query", &Level::ERROR),
    ];

    assert!(!every_unread && !ours_unread);
    assert_eq!(admitted, [true, false, true, true, false]);
}

/// A bare level is the program's own targets' alone: a dependency's log lines are written only where the value names its target.
///
/// Scenario: the filter is read from `warn`, from `trace`, and from `trace,sqlx::query=debug`, and asked of the program's targets, of the database's driver's reading of an address, and of its queries.
///
/// Expected behavior:
/// - none was unread;
/// - `warn` admits the program's lines at `warn` and not at `info`, and `trace` its lines at `trace`;
/// - neither admits a line of the driver, at `error` either;
/// - `trace,sqlx::query=debug` admits the driver's queries at `debug`, and not its reading of an address, whose target does not open with the one that it names.
#[test]
fn a_bare_level_is_the_programs_own_targets_alone() {
    let [
        (warn, warn_unread),
        (trace, trace_unread),
        (named, named_unread),
    ] = ["warn", "trace", "trace,sqlx::query=debug"]
        .map(|given| filter(Some(OsString::from(given))));

    let admitted = [
        warn.would_enable(ENGINE, &Level::WARN),
        warn.would_enable("firstorder", &Level::INFO),
        trace.would_enable("firstorder_board_api", &Level::TRACE),
        warn.would_enable("sqlx_postgres::options::parse", &Level::WARN),
        trace.would_enable("sqlx_postgres::options::parse", &Level::ERROR),
        trace.would_enable("sqlx::query", &Level::ERROR),
        named.would_enable("sqlx::query", &Level::DEBUG),
        named.would_enable("sqlx_postgres::options::parse", &Level::WARN),
    ];

    assert!(!warn_unread && !trace_unread && !named_unread);
    assert_eq!(
        admitted,
        [true, false, true, false, false, false, true, false]
    );
}

/// An empty value, or one of spaces alone, is the default, as no value is, and is not told.
///
/// Scenario: the filter is read from the empty value and from two spaces.
///
/// Expected behavior:
/// - neither is unread;
/// - each admits the program's lines at `warn` and not at `info`, and no line of the database's driver.
#[test]
fn an_empty_value_is_the_default() {
    for given in ["", "  "] {
        let (read, unread) = filter(Some(OsString::from(given)));

        assert!(!unread, "{given:?}");
        assert!(read.would_enable("firstorder", &Level::WARN), "{given:?}");
        assert!(!read.would_enable("firstorder", &Level::INFO), "{given:?}");
        assert!(
            !read.would_enable("sqlx::query", &Level::ERROR),
            "{given:?}"
        );
    }
}

/// A value that the filter does not read, that holds a bare word that is no level, a target with a space in it, or that is no text, leaves the default in force, and is told as unread.
///
/// Scenario: the filter is read from a level that is none, `firstorder=loud`; from the bare words `wran`, `warning` and `firstorder`; from `,`, whose two words are empty; from a level, a line's end and a target; and from a value that is no UTF-8.
///
/// Expected behavior:
/// - each is unread;
/// - each admits the program's lines at `warn` and not at `info`.
#[test]
fn an_unread_value_leaves_the_default() {
    for given in [
        OsString::from("firstorder=loud"),
        OsString::from("wran"),
        OsString::from("warning"),
        OsString::from("firstorder"),
        OsString::from(","),
        OsString::from("warn\nsqlx=trace"),
        OsString::from_vec(vec![0xff]),
    ] {
        let (read, unread) = filter(Some(given.clone()));

        assert!(unread, "{given:?}");
        assert!(read.would_enable("firstorder", &Level::WARN), "{given:?}");
        assert!(!read.would_enable("firstorder", &Level::INFO), "{given:?}");
    }
}
