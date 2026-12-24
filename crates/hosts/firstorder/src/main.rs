// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It makes its parts once, as one value, its version, its rules, its judgements, the reader of its database, its server, the forge that `dev read` asks and the server's engine reads, what `doctor --replay` replays with, the transport of the card commands and their keys, and hands them, its words and its input to the commands, and exits with the status that they answer.

mod card;
mod cases;
mod database;
mod doctor;
mod machine;
mod policy;
mod read;
mod refusals;
mod serve;

/// A test database's whole address, as the program's own tests give it to the program: one file, which each of them reaches here.
#[cfg(test)]
#[path = "../tests/shared/handed.rs"]
mod handed;
/// A refusal's parts, read apart, as the program's own tests read them: one file, which each of them reaches here.
#[cfg(test)]
#[path = "../tests/shared/refused.rs"]
mod refused;
/// A database that no server answers, which the program's own tests and the built program's both name: one file, which both reach.
#[cfg(test)]
#[path = "../tests/shared/unreached.rs"]
mod unreached;

use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's input and output"
)]
fn main() -> std::io::Result<ExitCode> {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    let database = database::Reader {
        variable: std::env::var_os(cli::DATABASE_VARIABLE),
    };
    let server = serve::Server {
        forge: read::OnGitHub {
            address: landing_infrastructure::ADDRESS,
            token: std::env::var_os(cli::FORGE_TOKEN_VARIABLE),
        },
        settings: serve::SETTINGS,
        errors: said,
    };
    let credentials = card::place(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    );
    let called = client::Http::new(
        client::found(
            std::env::var_os(client::URL_VARIABLE),
            std::env::var_os(client::TOKEN_VARIABLE),
            || card::filed(credentials.as_deref()),
        ),
        client::CALL,
    );
    let exit = cli::run(
        &program(&database, &server, &called),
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

/// Returns the program, its parts made of `database`, `server`, the server's forge and `transport`, which the program's environment fills, and of its own rules, judgements, replay and keys. `main` and the tests of the composed program make it here alone, so that a part that enters `cli::Program` enters here.
pub(crate) fn program<'a>(
    database: &'a database::Reader,
    server: &'a serve::Server<'a>,
    transport: &'a dyn client::Transport,
) -> cli::Program<'a> {
    cli::Program {
        version: env!("CARGO_PKG_VERSION"),
        rules: &cases::Recorded,
        judgements: &policy::Contexts,
        database,
        serve: server,
        dev_read: &server.forge,
        doctor_replay: &DOCTOR,
        transport,
        keys: &card::Fresh,
    }
}

/// Writes `line` to the program's standard error, as one line; a line that cannot be written is lost, since nothing else would read why.
#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's input and output"
)]
fn said(line: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "{line}");
}
