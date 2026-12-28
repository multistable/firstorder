// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It sets up its one logger, makes its parts once, as one value, its version, its rules, its judgements, the reader of its database, its server, the forge that `dev read` asks and the server's engine reads, the machine that `up` runs on, what `doctor --replay` replays with and what `migrate`, `org create` and `org list` work on a database with, the transport of the card commands and their keys, and hands them, its words and its input to the commands, and exits with the status that they answer. Started under one other name, it is no command: it is the supervisor of an attempt on this machine.

mod card;
mod cases;
mod credentials;
mod database;
mod doctor;
mod logging;
mod machine;
mod org;
mod policy;
mod read;
mod refusals;
mod serve;
mod tables;
mod up;

/// What a logger writes, kept in a test's memory: one file, which every test that reads log lines reaches.
#[cfg(test)]
#[path = "../../../utils/pg/tests/shared/captured.rs"]
mod captured;
/// A test database's whole address, as the program's own tests give it to the program: one file, which each of them reaches here.
#[cfg(test)]
#[path = "../tests/shared/handed.rs"]
mod handed;
/// A log line as the program's own tests read it, and the engine's as they expect it: one file, which the built program's tests reach too.
#[cfg(test)]
#[path = "../tests/shared/logged.rs"]
mod logged;
/// The board's store with a unit's end that the test chooses, which the tests of `serve`'s first token, of `up`'s credential and of `org create` each hand their step: one file, which each reaches here.
#[cfg(test)]
#[path = "../tests/shared/lossy.rs"]
mod lossy;
/// A refusal's parts, read apart, as the program's own tests read them: one file, which each of them reaches here.
#[cfg(test)]
#[path = "../tests/shared/refused.rs"]
mod refused;
/// A database that no server answers, which the program's own tests and the built program's both name: one file, which both reach.
#[cfg(test)]
#[path = "../tests/shared/unreached.rs"]
mod unreached;

use std::os::fd::AsFd as _;
use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's input and output"
)]
fn main() -> std::io::Result<ExitCode> {
    let mut words = std::env::args_os();
    // Before any word is read: what follows is an attempt's folder and its program, and no command's.
    if words.next().is_some_and(|name| name == runner::SUPERVISOR) {
        let output = std::io::stderr();
        let answer = &mut std::io::stdout();
        return Ok(runner::supervise(words, answer, output.as_fd()));
    }
    logging::set_up(std::env::var_os(cli::LOG_VARIABLE), std::io::stderr);
    let words: Vec<_> = words.collect();
    let database = database::Reader {
        variable: std::env::var_os(cli::DATABASE_VARIABLE),
    };
    let server = serve::Server {
        forge: read::OnGitHub {
            address: landing_infrastructure::ADDRESS,
            token: std::env::var_os(cli::FORGE_TOKEN_VARIABLE),
        },
        settings: serve::SETTINGS,
    };
    let machine = up::Machine {
        server: &server,
        folder: std::env::current_dir().unwrap_or_default(),
        users: ["USER", "LOGNAME"].map(std::env::var_os),
        credentials: card::place(
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        ),
        homes: up::Homes {
            home: std::env::var_os("HOME"),
            data: std::env::var_os("XDG_DATA_HOME"),
            cache: std::env::var_os("XDG_CACHE_HOME"),
            runtime: std::env::var_os("XDG_RUNTIME_DIR"),
        },
        starts: &up::start,
    };
    let called = client::Http::new(
        client::found(
            std::env::var_os(client::URL_VARIABLE),
            std::env::var_os(client::TOKEN_VARIABLE),
            || card::filed(machine.credentials.as_deref()),
        ),
        client::CALL,
    );
    let exit = cli::run(
        &program(&database, &machine, &called),
        &words,
        std::io::stdin().lock(),
        &mut std::io::stdout(),
    )?;
    Ok(ExitCode::from(exit))
}

/// What `doctor --replay` replays with: the database's connections set as `serve`'s are.
const DOCTOR: doctor::Doctor = doctor::Doctor {
    timeouts: serve::SETTINGS.timeouts,
};

/// What `migrate`, `org create` and `org list` work on a database with: its connections set as `serve`'s are.
const OPERATOR: org::Operator = org::Operator {
    timeouts: serve::SETTINGS.timeouts,
};

/// Returns the program, its parts made of `database`, `machine`, the machine's server, that server's forge and `transport`, which the program's environment fills, and of its own rules, judgements, replay and keys. `main` and the tests of the composed program make it here alone, so that a part that enters `cli::Program` enters here.
pub(crate) fn program<'a>(
    database: &'a database::Reader,
    machine: &'a up::Machine<'a>,
    transport: &'a dyn client::Transport,
) -> cli::Program<'a> {
    cli::Program {
        version: env!("CARGO_PKG_VERSION"),
        rules: &cases::Recorded,
        judgements: &policy::Contexts,
        database,
        serve: machine.server,
        up: machine,
        dev_read: &machine.server.forge,
        doctor_replay: &DOCTOR,
        operate: &OPERATOR,
        transport,
        keys: &card::Fresh,
    }
}
