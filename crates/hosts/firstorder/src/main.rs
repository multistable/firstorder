// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It sets up its one logger, makes its parts once, as one value, its version, its rules, its judgements, the reader of its database, its server, the forge that `dev read` and `dev guards` ask and the server's engine reads, the machine that `up` runs on, what `serve`, `dev replay` and the commands of organisations open a database with, what `pool run` runs a pool's runner with, the transport of the card commands and their keys, and the clocks of `smoke` and `doctor`, and hands them, its words and its input to the commands, and exits with the status that they answer. In two roles it is no command, and reads none: started under one other name, it is the supervisor of an attempt on this machine; and given one word, it is a scripted turn, the program that such an attempt runs.

mod card;
mod cases;
mod credentials;
mod database;
mod logging;
mod machine;
mod org;
mod policy;
/// What runs a pool's runner (of a pool), for `pool run`.
mod pool {
    pub(crate) mod run;
}
mod read;
mod refusals;
mod replay;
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
/// The board's store with a unit's end that the test chooses, which the tests of `up`'s credential, of `org create`, of `org invite` and of `automation create` each hand their step: one file, which each reaches here.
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
use std::sync::Arc;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's input and output, and that names its clocks"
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
    // Before the commands read a word: this one is a role that a pool's launcher starts, and none of theirs.
    if let Some((role, words)) = words.split_first()
        && role == turn::SCRIPTED
    {
        let machine = turn::Machine {
            server: std::env::var(client::URL_VARIABLE).unwrap_or_default(),
            given: std::env::current_dir()?,
            own: std::env::var_os(client::TOKEN_FILE_VARIABLE).map(Into::into),
            now: || jiff::Timestamp::now().into(),
            ran: std::time::Instant::now,
        };
        return Ok(turn::run(words, &machine, &mut std::io::stdout()));
    }
    let database = database::Reader {
        variable: std::env::var_os(cli::DATABASE_VARIABLE),
        beside: std::env::var_os(cli::PASSWORD_VARIABLE),
    };
    let server = serve::Server {
        forge: read::OnGitHub {
            address: landing_infrastructure::ADDRESS,
            token: std::env::var_os(cli::FORGE_TOKEN_VARIABLE),
            outward: &outward::Outward::new,
        },
        opener: database::Opener {
            regions: database::REGION_VARIABLES.map(std::env::var_os),
            clock: jiff::Timestamp::now,
            identity: Arc::new(database::Workload),
        },
        settings: serve::SETTINGS,
    };
    let homes = machine::Homes::read(std::env::var_os);
    let machine = up::Machine {
        server: &server,
        folder: std::env::current_dir().unwrap_or_default(),
        users: ["USER", "LOGNAME"].map(std::env::var_os),
        credentials: card::place(&homes),
        homes,
        starts: &up::start,
        output: up::Output::of(&std::io::stdout()),
    };
    let called = client::Http::new(
        card::server(
            card::Variables {
                url: std::env::var_os(client::URL_VARIABLE),
                token: std::env::var_os(client::TOKEN_VARIABLE),
                token_file: std::env::var_os(client::TOKEN_FILE_VARIABLE),
            },
            machine.credentials.as_deref(),
        ),
        client::CALL,
    );
    let pool = pool::run::Pool {
        url: std::env::var_os(client::URL_VARIABLE),
        now: || jiff::Timestamp::now().into(),
    };
    let exit = cli::run(
        &program(&database, &machine, &pool, &called),
        &words,
        std::io::stdin().lock(),
        &mut std::io::stdout(),
    )?;
    Ok(ExitCode::from(exit))
}

/// Returns the program, its parts made of `database`, `machine`, the machine's server, that server's forge and opener of a database, `pool` and `transport`, which the program's environment fills, and of its own rules, judgements, keys and clocks. `main` and the tests of the composed program make it here alone, so that a part that enters `cli::Program` enters here.
#[expect(
    clippy::disallowed_methods,
    reason = "this names the clock by which `doctor` and `dev guards` say when they looked, for the host alone"
)]
pub(crate) fn program<'a>(
    database: &'a database::Reader,
    machine: &'a up::Machine<'a>,
    pool: &'a pool::run::Pool,
    transport: &'a dyn client::Transport,
) -> cli::Program<'a> {
    cli::Program {
        version: env!("CARGO_PKG_VERSION"),
        rules: &cases::Recorded,
        judgements: &policy::Contexts,
        database,
        serve: machine.server,
        up: machine,
        pool,
        dev_read: &machine.server.forge,
        dev_guards: &machine.server.forge,
        dev_replay: &machine.server.opener,
        operate: &machine.server.opener,
        transport,
        keys: &card::Fresh,
        pace: &machine::Clock,
        now: || jiff::Timestamp::now().into(),
    }
}
