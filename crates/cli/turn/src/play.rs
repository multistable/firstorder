// SPDX-License-Identifier: Apache-2.0
//! One turn, from its work order to its end.

use std::io::Write;
use std::time::Duration;

use client::Stop;
use wire::Time;
use wire::board::Seconds;
use wire::flow::ToldEnding;

use crate::calls::{Calls, Halt};
use crate::{Given, Outside, SENTENCE, Script, Step, Waited};

/// The longest that a wait goes without a report, in seconds: half of the minute within which the server is to hear of a turn.
const QUIET: u32 = 30;

/// Plays the turn that `given` is of by `script`, and returns how it told that the turn ended. It writes [`SENTENCE`] to `said` first, which is the turn's own output.
///
/// It reports first, before any step, so that the server knows that the turn runs, or learns whether it is to. It then plays each step in order, and tells the end: `completed` after the last; `stopped` once a report's answer or a request to end says so, with no step more; and `over_deadline` once the minutes of the work order are over, counted from the claim, or from now where nothing says when that was. A script that does not read, for the reason that `script` gives in its place, ends the turn as `failed` with no step played, and the reason is written to `said`.
///
/// # Errors
///
/// Returns why the server hears the turn no more, so that its end is not told: a refusal that the same call would meet again, or the last of the tries of ten minutes.
pub fn play<O: Outside>(
    given: &Given,
    script: Result<Script, String>,
    outside: &O,
    said: &mut dyn Write,
) -> Result<ToldEnding, Box<Stop>> {
    say(said, SENTENCE);
    let from = given.claimed.unwrap_or_else(|| outside.now());
    let minutes = given.order.limits.minutes.get();
    let mut turn = Turn {
        outside,
        calls: Calls::new(outside, &given.order, &given.token),
        limit: from.plus_seconds(minutes.saturating_mul(60)),
    };
    let how = match turn.played(script, said) {
        Ok(()) => ToldEnding::Completed,
        Err(Halt::Ends(how)) => how,
        Err(Halt::Unheard(stop)) => return Err(stop),
    };
    turn.calls.end(how)?;
    Ok(how)
}

/// Writes `line` to `said`. A turn whose output cannot be written is played all the same, since what it tells the server is what counts.
pub(crate) fn say(said: &mut dyn Write, line: &str) {
    let _ = writeln!(said, "{line}");
}

/// A turn that is played.
struct Turn<'a, O: Outside> {
    /// What stands outside it.
    outside: &'a O,
    /// Its calls.
    calls: Calls<'a, O>,
    /// When its limit is reached.
    limit: Time,
}

impl<O: Outside> Turn<'_, O> {
    /// Plays the turn's first report and each step of `script`.
    ///
    /// # Errors
    ///
    /// Returns why it goes no further: it ends before the script does, or it is heard no more.
    fn played(&mut self, script: Result<Script, String>, said: &mut dyn Write) -> Result<(), Halt> {
        self.calls.report(None)?;
        let script = script.map_err(|why| {
            say(said, &why);
            Halt::Ends(ToldEnding::Failed)
        })?;
        for step in script.steps {
            // A request to end that came between two waits is found here.
            self.waited(0)?;
            match step {
                Step::Report { doing } => self.calls.report(Some(doing))?,
                Step::Wait { seconds } => self.wait(seconds)?,
            }
        }
        Ok(())
    }

    /// Waits for `seconds`, and reports each [`QUIET`] meanwhile.
    ///
    /// # Errors
    ///
    /// As [`played`](Self::played).
    fn wait(&mut self, seconds: Seconds) -> Result<(), Halt> {
        let mut left = seconds.get().get();
        while left > 0 {
            left -= self.waited(left.min(QUIET))?;
            if left > 0 {
                self.calls.report(None)?;
            }
        }
        Ok(())
    }

    /// Waits for `seconds` at most, no further than the turn's limit, and returns how many it waited.
    ///
    /// # Errors
    ///
    /// Returns that the turn ends: over its deadline, where its limit is reached already, or stopped, where it is asked to end.
    fn waited(&self, seconds: u32) -> Result<u32, Halt> {
        let within = self.limit.seconds_since(self.outside.now());
        let Ok(within @ 1..) = u32::try_from(within.clamp(0, i64::from(u32::MAX))) else {
            return Err(Halt::Ends(ToldEnding::OverDeadline));
        };
        let seconds = seconds.min(within);
        match self.outside.wait(Duration::from_secs(seconds.into())) {
            Waited::Through => Ok(seconds),
            Waited::AskedToEnd => Err(Halt::Ends(ToldEnding::Stopped)),
        }
    }
}
