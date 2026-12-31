// SPDX-License-Identifier: Apache-2.0
//! One turn, from its work order to its end.

use std::io::Write;
use std::time::Duration;

use client::Stop;
use wire::flow::ToldEnding;

use crate::calls::{Calls, Halt};
use crate::{Given, Outside, SENTENCE, Script, Step};

/// Plays the turn that `given` is of by `script`, and returns how it told that the turn ended. It writes [`SENTENCE`] to `said` first, which is the turn's own output.
///
/// It reports that sentence first, before any step, whatever the script is, so that the server is told that no agent runs, and answers whether the turn is to go on. It then plays each step in order, and tells the end: `completed` after the last; `stopped` once a report's answer or a request to end says so, with no step more; and `over_deadline` once the minutes of the work order are over, counted from the claim, or from now where nothing says when that was. A script that does not read, for the reason that `script` gives in its place, ends the turn as `failed` with no step played, and so does a report whose words the server refuses, with no step more: the reason is written to `said`.
///
/// # Errors
///
/// Returns why the server hears the turn no more, so that its end is not told: a refusal that the same call would meet again, or the last of the tries, once the server took no call for ten minutes.
pub fn play<O: Outside>(
    given: &Given,
    script: Result<Script, String>,
    outside: &O,
    said: &mut dyn Write,
) -> Result<ToldEnding, Box<Stop>> {
    say(said, SENTENCE);
    let mut calls = Calls::new(outside, given);
    let how = match played(&mut calls, script, said) {
        Ok(()) => ToldEnding::Completed,
        Err(Halt::Ends(how)) => how,
        Err(Halt::Untaken(why)) => {
            let refusal = &why.refusal;
            say(
                said,
                &format!("The server does not take what the turn reports: {refusal}"),
            );
            ToldEnding::Failed
        }
        Err(Halt::Unheard(why)) => return Err(why),
    };
    calls.end(how)?;
    Ok(how)
}

/// Writes `line` to `said`. A turn whose output cannot be written is played all the same, since what it tells the server is what counts.
pub(crate) fn say(said: &mut dyn Write, line: &str) {
    let _ = writeln!(said, "{line}");
}

/// Makes the turn's first report by `calls`, and plays each step of `script`.
///
/// # Errors
///
/// Returns why it goes no further: it ends before the script does, or it is heard no more.
fn played<O: Outside>(
    calls: &mut Calls<'_, O>,
    script: Result<Script, String>,
    said: &mut dyn Write,
) -> Result<(), Halt> {
    calls.report(SENTENCE.to_owned().try_into().ok())?;
    let script = script.map_err(|why| {
        say(said, &why);
        Halt::Ends(ToldEnding::Failed)
    })?;
    for step in script.steps {
        // What ends the turn between two steps that wait for nothing is found here.
        calls.wait(Duration::ZERO)?;
        match step {
            Step::Report { doing } => calls.report(Some(doing))?,
            Step::Wait { seconds } => {
                waited(calls, Duration::from_secs(seconds.get().get().into()))?;
            }
        }
    }
    Ok(())
}

/// Waits for `left`, a step's whole wait, and reports each time that the turn was quiet for as long as it may be, the steps before this one counted in.
///
/// # Errors
///
/// As [`played`].
fn waited<O: Outside>(calls: &mut Calls<'_, O>, mut left: Duration) -> Result<(), Halt> {
    while !left.is_zero() {
        if calls.quiet().is_zero() {
            calls.report(None)?;
        }
        let part = left.min(calls.quiet());
        calls.wait(part)?;
        left -= part;
    }
    Ok(())
}
