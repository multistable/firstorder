// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, and with the status to exit with.
//!
//! There is one command today, `describe`. A line that is not a command is answered too: the refusal says what to run instead.

use std::ffi::OsString;
use std::io::{ErrorKind, Write};

use wire::{Code, Description, Envelope, NextAction, Refusal};

/// The program's name, as a caller types it.
const PROGRAM: &str = "firstorder";
/// The one command, as a caller types it.
const DESCRIBE: &str = "firstorder describe";

/// Answers the `words` that follow the program's name: writes one line to `output`, and returns the status to exit with.
///
/// `version` is the program's. A caller that closed the output has read all that it wants, so that is no error.
///
/// # Errors
///
/// Where `output` cannot be written to for any other reason.
///
/// # Examples
///
/// ```
/// let mut output = Vec::new();
/// let exit = firstorder_cli::run(&["describe".into()], "1.2.3", &mut output)?;
/// assert_eq!(exit, 0);
/// assert!(output.ends_with(b"\n"));
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn run(
    words: &[OsString],
    version: &'static str,
    output: &mut impl Write,
) -> std::io::Result<u8> {
    let answer = answer(words, version);
    let line = serde_json::to_string(&answer)? + "\n";
    let written = output
        .write_all(line.as_bytes())
        .and_then(|()| output.flush());
    match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
        Ok(()) | Err(_) => Ok(answer.exit()),
    }
}

/// Returns the answer to `words`.
fn answer(words: &[OsString], version: &'static str) -> Envelope<Description> {
    if words == ["describe"] {
        return Envelope::answered(DESCRIBE, Description::of(version), Vec::new());
    }
    Envelope::refused(
        PROGRAM,
        Refusal::new(
            Code::Usage,
            "This line names no command, or gives one more than it takes.",
        ),
        "Give `describe` and nothing after it: it is the only command there is today.",
        vec![NextAction::literal(
            DESCRIBE,
            "Say what the program is, and the parts that it is made of.",
        )],
    )
}
