// SPDX-License-Identifier: Apache-2.0
//! The values that stand in for the program's parts when a test runs the commands, each written once, and the program made of them, which a test gives the parts that it asks in place of. The crate hands them up under the feature `testing`, for its own tests, its unit tests and the program's.

use std::ffi::OsString;
use std::io::{BufRead, ErrorKind};
use std::time::Duration;

use client::{Call, Response, Stop, Transport};
use serde_json::{Value, json};
use wire::access::{CallerView, Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations};
use wire::board::{CommandKey, ReplayFound};
use wire::landing::{ForgeFailure, GuardLine, PullFound, PullRef, RepositoryName};
use wire::policy::Policy;
use wire::{Code, PoolRan, Problem, Refusal, Sample, Saying, Served, Step, Up};

use crate::serving::smoke::waits::of;
use crate::{
    AddressRead, Addresses, Asked, DatabaseGiven, DevGuards, DevRead, DevReplay, Granted, Inviting,
    Judgements, KeptWith, Keys, Operate, Pace, Program, Refused, Rested, Ruled, Rules, RunPool,
    Running, Serve, Serving, Start, Timer, Uncreated, run,
};

/// Rules that know no rule.
pub struct NoRules;

impl Rules for NoRules {
    fn answer(&self, _: &str, _: &Value) -> Ruled {
        Ruled::NoSuchRule
    }
}

/// Judgements that refuse nothing. No test of the command line reaches them: a policy is judged only once it is read from a folder, and no folder that these tests name holds one.
pub struct NoJudgements;

impl Judgements for NoJudgements {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        Vec::new()
    }
}

/// A database that `FIRSTORDER_DATABASE` names with the value that it is given, in an environment that gives no password, and whose reader finds in every text what `reading` says.
pub struct Named {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub variable: Option<OsString>,
    /// What its reader finds in every text.
    pub reading: AddressRead,
}

impl Addresses for Named {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn gives_password(&self) -> bool {
        false
    }

    fn read(&self, _: &str) -> AddressRead {
        self.reading.clone()
    }
}

/// No database named, and every text read as an address.
static UNNAMED: Named = Named {
    variable: None,
    reading: AddressRead::Address,
};

/// A server that serves nothing. No test of the command line reaches it but the censuses, which run its examples. Reached, it refuses with `bug`.
pub struct NoServer;

impl Serve for NoServer {
    fn serve(
        &self,
        _: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line serves.",
            "Serve in a test of the built program.",
        ))
    }
}

/// A machine that brings nothing up. No test of the command line reaches it but those of `up`, which give their own, and the census, which runs its examples. Reached, it refuses with `bug`.
pub struct NoStart;

impl Start for NoStart {
    fn up(&self, _: Option<&str>, _: &mut dyn FnMut(&Saying) -> bool) -> Result<Up, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line brings the program up.",
            "Bring it up with a stand-in of the test of `up`.",
        ))
    }
}

/// A cluster that runs no pool. No test of the command line reaches it but those of `pool run`, which give their own, and the census, which runs its example. Reached, it refuses with `bug`.
pub struct NoPool;

impl RunPool for NoPool {
    fn run(&self, _: Running, _: &mut dyn FnMut(&Saying) -> bool) -> Result<PoolRan, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line runs a pool.",
            "Run it with a stand-in of the test of `pool run`.",
        ))
    }
}

/// A forge that refuses every ask with `bug`: no test of the command line asks a forge. The tests of `dev read` and of `dev guards`, and the census, which runs its examples, give forges of their own.
pub struct NoDevRead;

impl DevRead for NoDevRead {
    fn read(&self, _: &[PullRef]) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line asks a forge.",
            "Ask a stand-in forge of the test of `dev read`.",
        ))
    }
}

impl DevGuards for NoDevRead {
    fn guards(
        &self,
        _: &[RepositoryName],
    ) -> Result<Vec<Result<Vec<GuardLine>, ForgeFailure>>, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line asks a forge.",
            "Ask a stand-in forge of the test of `dev guards`.",
        ))
    }
}

/// A server that refuses every call with `bug`: no test of the command line calls a server. The tests of the card commands, and the census, which runs their examples, give servers of their own.
pub struct NoCalls;

impl Transport for NoCalls {
    fn call(&self, _: &Call<'_>) -> Result<Response, Box<Stop>> {
        Err(Box::new(Stop::new(
            Code::Bug,
            "No test of the command line calls a server.",
            "Call a stand-in server of the tests of the card commands.",
        )))
    }
}

/// Keys that make `k1` each time.
pub struct OneKey;

impl Keys for OneKey {
    fn fresh(&self) -> Result<CommandKey, Box<Refused>> {
        "k1".parse().map_err(|refusal: Refusal| {
            Refused::bug(&format!(
                "The stand-in's key `k1` does not read as a key: {refusal}"
            ))
        })
    }
}

/// A time that passes only as a command rests, so that no test waits, and that asks the program to end in place of a rest, once it has rested as often as it is given; never, where it is given nothing.
#[derive(Default)]
pub struct Rests {
    /// How many rests are whole before the program is asked to end.
    pub before: Option<u32>,
}

impl Pace for Rests {
    fn begin(&self) -> Result<Box<dyn Timer>, Box<Refused>> {
        let left = self.before;
        let passed = Duration::ZERO;
        Ok(Box::new(Resting { left, passed }))
    }
}

/// The time of one command, as [`Rests`] tells it.
struct Resting {
    /// How many more rests are whole; every one, where none is given.
    left: Option<u32>,
    /// How long the command has rested.
    passed: Duration,
}

impl Timer for Resting {
    fn passed(&self) -> Duration {
        self.passed
    }

    fn rest(&mut self, time: Duration) -> Rested {
        if self.left == Some(0) {
            return Rested::Interrupted;
        }
        self.left = self.left.map(|left| left.saturating_sub(1));
        self.passed = self.passed.saturating_add(time);
        Rested::Whole
    }
}

/// A replay that no test of the command line reaches but those of `dev replay`, which give their own. Reached, it refuses with `bug`.
pub struct NoReplay;

impl DevReplay for NoReplay {
    fn replay(&self, _: &DatabaseGiven) -> Result<ReplayFound, Box<Refused>> {
        Err(Refused::new(
            Code::Bug,
            "No test of the command line replays.",
            "Replay with a stand-in of the test of `dev replay`.",
        ))
    }
}

/// The part of the commands of organisations that no test of the command line reaches but their own, which give parts of theirs, and the census, which runs their examples. Reached, it refuses with `bug`.
pub struct NoOperate;

impl NoOperate {
    /// Returns the refusal that each call is given.
    fn reached() -> Box<Refused> {
        Refused::new(
            Code::Bug,
            "No test of the command line works on a database.",
            "Work with a stand-in of the tests of the commands of organisations.",
        )
    }
}

impl Operate for NoOperate {
    fn migrate(
        &self,
        _: &DatabaseGiven,
        _: Granted<'_>,
        _: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        Err(Self::reached())
    }

    fn create(&self, _: &DatabaseGiven, _: &Asked, _: &KeptWith) -> Result<OrgCreated, Uncreated> {
        Err(Self::reached().into())
    }

    fn invite(&self, _: &DatabaseGiven, _: &Inviting) -> Result<OrgInvited, Box<Refused>> {
        Err(Self::reached())
    }

    fn list(
        &self,
        _: &DatabaseGiven,
        _: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        Err(Self::reached())
    }
}

/// Returns the words of `line`, parted by spaces, with each quote kept as the mark that it is: the way that a test makes the words of a line that it writes, where no word holds a space. A line that a person would copy into a shell, as an example is, is parted by [`shell_words`].
#[must_use]
pub fn words(line: &str) -> Vec<OsString> {
    line.split_whitespace().map(OsString::from).collect()
}

/// Returns the words of `line` as a caller's shell would hand them to the program, for double and single quotes: a quoted part keeps its spaces and loses its quotes, and joins what it touches. Returns none where a quote is never closed, which a shell does not run. Every other mark stands as it is written, `\\` and `$` too, which a shell reads otherwise.
#[must_use]
pub fn shell_words(line: &str) -> Option<Vec<OsString>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for mark in line.chars() {
        match quote {
            Some(open) if mark == open => quote = None,
            None if mark == '"' || mark == '\'' => {
                quote = Some(mark);
                // A quote opens a word even where it holds nothing.
                word.get_or_insert_default();
            }
            None if mark.is_whitespace() => words.extend(word.take().map(OsString::from)),
            Some(_) | None => word.get_or_insert_default().push(mark),
        }
    }
    words.extend(word.map(OsString::from));
    quote.is_none().then_some(words)
}

/// Answers `line`, the words after the program's name parted by spaces, as `program` would, with `input` as its standard input: the status to exit with, and all that it printed, as each test of the commands runs a line.
///
/// # Errors
///
/// What `run` fails with, and `InvalidData` where what it printed is no UTF-8.
pub fn answered(
    program: &Program<'_>,
    line: &str,
    input: impl BufRead,
) -> std::io::Result<(u8, String)> {
    ran(program, &words(line), input)
}

/// Answers `words`, those after the program's name, each as a caller's shell hands it over, as `program` would, with `input` as its standard input: the status to exit with, and the one line that it printed, read as JSON. It is the one way that a test reads an answer as JSON; one that judges the printed text itself runs its line by [`answered`].
///
/// # Errors
///
/// What `run` fails with, and `InvalidData` where what it printed is not one line of JSON.
pub fn answered_json(
    program: &Program<'_>,
    words: &[OsString],
    input: impl BufRead,
) -> std::io::Result<(u8, Value)> {
    let (exit, printed) = ran(program, words, input)?;
    if printed.lines().count() != 1 {
        let why = format!("The program printed more or less than one line: {printed:?}");
        return Err(std::io::Error::new(ErrorKind::InvalidData, why));
    }
    let said = serde_json::from_str(&printed)
        .map_err(|error| std::io::Error::new(ErrorKind::InvalidData, error))?;
    Ok((exit, said))
}

/// Answers `words` as `program` would, with `input` as its standard input: the status to exit with, and all that it printed.
fn ran(
    program: &Program<'_>,
    words: &[OsString],
    input: impl BufRead,
) -> std::io::Result<(u8, String)> {
    let mut output = Vec::new();
    let exit = run(program, words, input, &mut output)?;
    let printed = String::from_utf8(output)
        .map_err(|error| std::io::Error::new(ErrorKind::InvalidData, error))?;
    Ok((exit, printed))
}

/// Returns the lines that the answer `said` offers to run next, in their order: an empty one for a next action that holds no line, so that a test which expects each line sees it.
#[must_use]
pub fn next_lines(said: &Value) -> Vec<&str> {
    let actions = said.get("next_actions").and_then(Value::as_array);
    actions
        .into_iter()
        .flatten()
        .map(|action| {
            let line = action.get("command").and_then(Value::as_str);
            line.unwrap_or_default()
        })
        .collect()
}

/// Returns each line that `action`, a next action, stands for once its placeholder is filled: one for each value that the action says its placeholder takes, one with a word of the caller's where it says none, and the line itself where it has no placeholder. What is no text is filled in as an empty one, so that a test which runs each line sees it.
#[must_use]
pub fn filled(action: &Value) -> Vec<String> {
    let line = action.get("command").and_then(Value::as_str);
    let line = line.unwrap_or_default();
    let params = action.get("params").and_then(Value::as_object);
    let Some((name, param)) = params.and_then(|params| params.iter().next()) else {
        return vec![line.to_owned()];
    };
    let with = |value: &str| line.replace(&format!("<{name}>"), value);
    match param.get("enum").and_then(Value::as_array) {
        Some(values) => {
            let values = values.iter();
            values
                .map(|value| with(value.as_str().unwrap_or_default()))
                .collect()
        }
        None => vec![with("words")],
    }
}

/// Returns how long `smoke` waits for `step` at the most, from when the step before it came. The program's tests hold it to the times of the flow, which the command line cannot read.
#[must_use]
pub const fn longest_wait(step: Step) -> Duration {
    of(step).longest
}

/// Returns `describe` as an answer offers it to run next, whole: its line and its sentence. Both are written here by hand, and never read from the command's entry, so that a test which expects them fails where the entry says another.
#[must_use]
pub fn describe_action() -> Value {
    json!({
        "command": "firstorder describe",
        "description": "Say what the program is, and the parts that it is made of; or, with a command's words after it, say that command whole.",
    })
}

/// Returns the program of version `1.2.3` made of the stand-ins above, with no database named and every text read as an address, keys that make `k1`, and a clock that stands at the instant of the samples, `2026-12-19T08:00:00Z`. A test gives the parts that it asks in place of these, as `Program { transport: &server, ..program() }`, so that a part that enters `Program` enters here alone.
#[must_use]
pub fn program() -> Program<'static> {
    Program {
        version: "1.2.3",
        rules: &NoRules,
        judgements: &NoJudgements,
        database: &UNNAMED,
        serve: &NoServer,
        up: &NoStart,
        pool: &NoPool,
        dev_read: &NoDevRead,
        dev_guards: &NoDevRead,
        dev_replay: &NoReplay,
        operate: &NoOperate,
        transport: &NoCalls,
        keys: &OneKey,
        pace: &Rests { before: None },
        now: || CallerView::sample().ends,
    }
}
