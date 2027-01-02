// SPDX-License-Identifier: Apache-2.0
//! The role of the built program that plays a scripted turn on a machine: it reads what the launcher left, takes the request to end from the machine, and exits as the turn went.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use client::{Http, Server, Stop};
use nix::sys::signal::{SigSet, Signal};
use serde_json::json;
use wire::Time;
use wire::flow::AttemptToken;

use crate::given::{Given, TOKEN, kept};
use crate::play::{play, say};
use crate::{Moment, Outside, Script, Waited};

/// The first word that starts the built program as a scripted turn: a role, as a supervisor's is, and no command.
pub const SCRIPTED: &str = "scripted-turn";

/// The longest that one call may take: short, since a turn that is asked to end during one tells its end only after it, by another. So what asks it to end is to give it more than twice this before it kills it.
const CALL: Duration = Duration::from_secs(10);

/// What the program gives a scripted turn of the machine that it runs on.
#[derive(Clone, Debug)]
pub struct Machine {
    /// The server's address, as the launcher gave it.
    pub server: String,
    /// The folder where the launcher left the attempt's files.
    pub given: PathBuf,
    /// The file of the turn's own in which it keeps its attempt's token, where its launcher names one, as one does whose folder cannot be written. None where that folder can be, as on a machine: the turn then keeps it in the file that the launcher left.
    pub own: Option<PathBuf>,
    /// The machine's clock, which can be set.
    pub now: fn() -> Time,
    /// Its clock that cannot be set, and that may stand still as the machine sleeps.
    pub ran: fn() -> Instant,
}

/// Plays the turn whose files `machine` names, its token put first in the file of its own where there is one, so that a command that it runs finds it there; writes what it says to `said`; and returns the status to exit with: 0 once the server was told how the turn ended, however that was; 1 where the turn could not begin; and that of the refusal where the server heard the turn no more, `away`'s where it did not answer.
///
/// `words` are those after the role's own: the path of a script's file, or none for the script that the program carries.
pub fn run(words: &[OsString], machine: &Machine, said: &mut dyn Write) -> ExitCode {
    let begun = Given::read(&machine.given).and_then(|given| {
        if let Some(own) = &machine.own {
            kept(own, given.token.as_str()).map_err(|error| {
                format!(
                    "The attempt's token could not be kept in `{}`: {error}.",
                    own.display()
                )
            })?;
        }
        let asked = requests()
            .map_err(|error| format!("The request to end cannot be listened for: {error}."))?;
        Ok((given, asked))
    });
    let (given, asked) = match begun {
        Ok(begun) => begun,
        Err(why) => {
            say(said, &why);
            return ExitCode::FAILURE;
        }
    };
    let outside = OnMachine {
        machine,
        began: (machine.ran)(),
        asked,
    };
    match play(&given, script(words), &outside, said) {
        Ok(how) => {
            say(said, &format!("The turn ended as {}.", json!(how)));
            ExitCode::SUCCESS
        }
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let fix = fix.unwrap_or_default();
            say(
                said,
                &format!("The server hears this turn no more. {refusal} {fix}"),
            );
            ExitCode::from(refusal.exit())
        }
    }
}

/// Returns the script whose file `words` name, or the one that the program carries where they name none.
///
/// # Errors
///
/// Returns why the file holds none.
fn script(words: &[OsString]) -> Result<Script, String> {
    let Some(path) = words.first() else {
        return Ok(Script::default());
    };
    let unread = |why: &dyn std::fmt::Display| {
        format!(
            "The script `{}` does not read, so none of it is played: {why}.",
            path.display()
        )
    };
    let text = fs::read(path).map_err(|error| unread(&error))?;
    Script::read(&text).map_err(|error| unread(&error))
}

/// Takes each `SIGTERM` of the process from now on, which no longer ends it, and returns where each is told.
///
/// It is to be called before the process has a second thread, since a thread that does not block the signal is ended by it, with the whole process.
///
/// # Errors
///
/// Returns why the machine does not let it.
fn requests() -> io::Result<Receiver<()>> {
    let term = SigSet::from(Signal::SIGTERM);
    term.thread_block()?;
    let (tell, asked) = mpsc::channel();
    thread::Builder::new().spawn(move || while term.wait().is_ok() && tell.send(()).is_ok() {})?;
    Ok(asked)
}

/// A machine that a turn is played on, and its request to end.
struct OnMachine<'a> {
    /// What the program gave of the machine.
    machine: &'a Machine,
    /// When the turn began, by the clock that cannot be set.
    began: Instant,
    /// Where each request to end is told.
    asked: Receiver<()>,
}

impl Outside for OnMachine<'_> {
    type Transport = Http;

    fn now(&self) -> Moment {
        Moment {
            time: (self.machine.now)(),
            ran: (self.machine.ran)().duration_since(self.began),
        }
    }

    fn wait(&self, long: Duration) -> Waited {
        match self.asked.recv_timeout(long) {
            Err(RecvTimeoutError::Timeout) => Waited::Through,
            // Where nothing listens for a request any more, nothing could ask the turn to end, so it ends now.
            Ok(()) | Err(RecvTimeoutError::Disconnected) => Waited::AskedToEnd,
        }
    }

    fn calling_with(&self, token: &AttemptToken) -> Http {
        let token = token.as_str().to_owned();
        let launcher = "the attempt's launcher";
        let server = Server::given((&self.machine.server, launcher), (token, launcher));
        Http::new(server, CALL)
    }

    fn keep(&self, token: &AttemptToken) -> io::Result<()> {
        let left = self.machine.given.join(TOKEN);
        kept(self.machine.own.as_ref().unwrap_or(&left), token.as_str())
    }
}
