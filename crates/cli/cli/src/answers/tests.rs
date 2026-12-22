// SPDX-License-Identifier: Apache-2.0
//! The writing of a line that a command says before its answer, which no caller can show: `run` says one only for a `serve` that serves, which reads its policy from disk, and the tests of the command line read none.

use std::io::{self, ErrorKind, Write};

use wire::Saying;

use super::sayer;

/// An output that refuses every write and every flush with `0`.
struct Refusing(ErrorKind);

impl Write for Refusing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(self.0))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::from(self.0))
    }
}

/// Returns the line that a server says once it listens on `127.0.0.1:54321`.
fn listening() -> Saying {
    Saying::Listening {
        address: "127.0.0.1:54321".to_owned(),
    }
}

/// A line that goes out is written whole, on a line of its own, and the command learns that it went out.
///
/// Scenario: a line that says where a server listens is said to an output that takes it.
///
/// Expected behavior:
/// - it went out, and no failure is kept;
/// - the output holds the line as JSON, and its newline.
#[test]
fn a_line_that_goes_out_is_written_on_a_line_of_its_own() {
    let mut output = Vec::new();
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(out);
    assert!(unwritten.is_none());
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "{\"said\":\"listening\",\"address\":\"127.0.0.1:54321\"}\n"
    );
}

/// A line that the output refuses did not go out: the command learns so, and keeps the failure that it ends with.
///
/// Scenario: a line that says where a server listens is said to an output that refuses every write, as a full device does.
///
/// Expected behavior:
/// - it did not go out;
/// - the failure kept is the output's own.
#[test]
fn a_line_that_the_output_refuses_did_not_go_out() {
    let mut output = Refusing(ErrorKind::StorageFull);
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(!out);
    assert_eq!(
        unwritten.map(|error| error.kind()),
        Some(ErrorKind::StorageFull)
    );
}

/// A line whose reader went away is no failure, as everywhere: the command goes on as though it went out.
///
/// Scenario: a line that says where a server listens is said to an output whose reader went away, which refuses every write with a broken pipe.
///
/// Expected behavior:
/// - it went out, as far as the command goes, and no failure is kept.
#[test]
fn a_line_whose_reader_went_away_is_no_failure() {
    let mut output = Refusing(ErrorKind::BrokenPipe);
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(out);
    assert!(unwritten.is_none());
}
