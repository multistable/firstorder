// SPDX-License-Identifier: Apache-2.0
//! The two programs of a build that this crate starts, `initdb` and `postgres`, and what it gives and hears of each.
//!
//! What stands here of Postgres's own, its arguments, its settings and what outranks them, the variables that it reads, the line that says it is ready and what it does with its standard input, is Postgres's to change: the crate's tests start stand-ins, which do as this file expects, and the tests of a real build in the host, `crates/hosts/firstorder/tests/postgres/`, which run where the door is asked for them, hold it to what Postgres does, but for three settings that none tries: the language of its words, the time zone of a new cluster, and that nobody is let in by a port.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, BufRead as _, BufReader, PipeReader};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use super::not_started::NotStarted;
use super::process::Process;
use crate::builds;
use crate::failure::said;
use crate::folders::PORT;

/// What the server says once it takes connections, in the one language that it is started in.
const READY: &str = "database system is ready to accept connections";

/// The most lines of a program that ended which are kept as its last words.
const KEPT: usize = 20;

/// The programs of one build.
pub(crate) struct Programs {
    /// The build's folder.
    build: PathBuf,
}

impl Programs {
    /// Returns the programs of the build that stands in the folder `build`.
    pub(crate) fn of(build: &Path) -> Self {
        Self {
            build: build.to_owned(),
        }
    }

    /// Checks that the build runs on this machine, and is of the pinned version, by asking its server for its version. A start that fails after it is the data's fault, and one that fails here the build's.
    ///
    /// # Errors
    ///
    /// [`NotStarted::NotRun`] where it does not.
    pub(crate) fn check(&self) -> Result<(), NotStarted> {
        let output = self
            .command("postgres")
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| self.not_run(said(&error)))?;
        let answer = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() {
            let words = Words::of(&output.stderr).text();
            return Err(self.not_run(format!(
                "asked for its version, it ended with {}, and said {words:?}",
                output.status
            )));
        }
        if answer
            .split_whitespace()
            .any(|word| word == builds::version())
        {
            return Ok(());
        }
        Err(self.not_run(format!(
            "asked for its version, it said {:?}, and not {}",
            answer.trim(),
            builds::version()
        )))
    }

    /// Makes a cluster in the folder `new`, which is absent: its text in UTF-8, sorted by Postgres's own collation `C.UTF-8` on every platform; one user, the superuser `postgres`, with no password, let in by the socket, which this program's user alone can open, and by no port.
    ///
    /// # Errors
    ///
    /// [`NotStarted::NotRun`] where the program does not start, and [`NotStarted::Ended`] where it fails.
    pub(crate) fn make(&self, new: &Path, lock: File) -> Result<(), NotStarted> {
        let mut folder = std::ffi::OsString::from("--pgdata=");
        folder.push(new);
        let output = self
            .command("initdb")
            .arg(folder)
            .args([
                "--username=postgres",
                "--auth-local=trust",
                "--auth-host=reject",
                "--encoding=UTF8",
                "--locale-provider=builtin",
                "--builtin-locale=C.UTF-8",
                "--locale=C",
                "--no-instructions",
            ])
            // Without it the machine's own zone is written into the cluster.
            .env("TZ", "UTC")
            // It starts a shell, and the system's `locale`.
            .env("PATH", "/usr/bin:/bin")
            .stdin(lock)
            .output()
            .map_err(|error| self.not_run(said(&error)))?;
        if output.status.success() {
            return Ok(());
        }
        Err(NotStarted::Ended {
            program: "initdb",
            status: output.status.to_string(),
            words: Words::of(&output.stderr).text(),
        })
    }

    /// Starts the server of the cluster in `cluster`, on a socket in the folder `socket` and on no port, and returns it once it takes connections. The first of its words are `-D`, that folder and `-k`, by which `serves` knows it again. It keeps `lock` as its standard input, and the processes that it starts inherit it, so the lock is held until the last of them has ended. It leads a process group of its own, so that a Ctrl-C at a person's terminal reaches this program and not the server, which ends where this program then drops it.
    ///
    /// # Errors
    ///
    /// [`NotStarted::NotRun`] where the program does not start, and [`NotStarted::Ended`] where it ends before it is ready.
    pub(crate) fn serve(
        &self,
        cluster: &Path,
        socket: &str,
        lock: File,
    ) -> Result<Process, NotStarted> {
        let not_run = |error: io::Error| self.not_run(said(&error));
        let (hears, says) = io::pipe().map_err(not_run)?;
        let mut command = self.command("postgres");
        command
            .arg("-D")
            .arg(cluster)
            .args(["-k", socket, "-p", PORT])
            .args(["-c", "listen_addresses="])
            .args(["-c", "unix_socket_permissions=0700"])
            // These outrank the cluster's own files, where a person may have set another value, and
            // decide whether the line that says it is ready is written here, and in which language.
            .args(["-c", "logging_collector=off"])
            .args(["-c", "log_destination=stderr"])
            .args(["-c", "log_min_messages=warning"])
            .args(["-c", "lc_messages=C"])
            .process_group(0)
            .stdin(lock)
            .stdout(Stdio::null())
            .stderr(says);
        let mut process = Process::of(command.spawn().map_err(not_run)?);
        // It holds a copy of the lock, and one of the pipe's end that the server writes to, which
        // would keep the pipe open once the server has ended.
        drop(command);

        match ready(hears).map_err(not_run)? {
            None => Ok(process),
            Some(words) => Err(NotStarted::Ended {
                program: "postgres",
                status: process.wait().map_err(not_run)?.to_string(),
                words: words.text(),
            }),
        }
    }

    /// Returns a command that runs the build's program `program`, with none of this program's environment. In the locale `C` its words are English; on macOS the server does not start in one that the machine lacks.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(self.build.join("bin").join(program));
        command.env_clear().env("LC_ALL", "C");
        command
    }

    /// Returns that the build does not run, and `why`.
    fn not_run(&self, why: String) -> NotStarted {
        NotStarted::NotRun {
            folder: self.build.clone(),
            why,
        }
    }
}

/// Reads what a server says until it says that it is ready, and returns its last words where it ends first. What a server that is ready says is read for as long as it lives, so that it never waits for a reader, and is not kept, since a line may quote what a person wrote.
fn ready(hears: PipeReader) -> io::Result<Option<Words>> {
    let mut hears = BufReader::new(hears);
    let mut words = Words::default();
    loop {
        let mut line = Vec::new();
        if hears.read_until(b'\n', &mut line)? == 0 {
            return Ok(Some(words));
        }
        let line = String::from_utf8_lossy(&line);
        if line.contains(READY) {
            thread::Builder::new()
                .name("postgres-says".to_owned())
                .spawn(move || io::copy(&mut hears, &mut io::sink()))?;
            return Ok(None);
        }
        words.hear(line.trim_end());
    }
}

/// The last lines that a program said.
#[derive(Default)]
struct Words(VecDeque<String>);

impl Words {
    /// Returns the last lines of `said`.
    fn of(said: &[u8]) -> Self {
        let mut words = Self::default();
        for line in String::from_utf8_lossy(said).lines() {
            words.hear(line);
        }
        words
    }

    /// Keeps `line`, and lets the oldest go where there would be too many.
    fn hear(&mut self, line: &str) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back(line.to_owned());
    }

    /// Returns the lines, in their order.
    fn text(self) -> String {
        Vec::from(self.0).join("\n")
    }
}
