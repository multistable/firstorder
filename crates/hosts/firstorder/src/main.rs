// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It makes its parts once, as one value, its version, its rules, its judgements, its server, the forge that `dev read` asks and the server's engine reads, what `doctor --replay` replays with, the transport of the card commands and their keys, and hands them, its words and its input to the commands, and exits with the status that they answer.

mod card;
mod cases;
mod doctor;
mod policy;
mod read;
mod refusals;
mod serve;

use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's input and output"
)]
fn main() -> std::io::Result<ExitCode> {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    let server = serve::Server {
        variable: std::env::var_os(cli::DATABASE_VARIABLE),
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
    let program = cli::Program {
        version: env!("CARGO_PKG_VERSION"),
        rules: &cases::Recorded,
        judgements: &policy::Contexts,
        serve: &server,
        dev_read: &server.forge,
        doctor_replay: &doctor::Doctor {
            timeouts: serve::SETTINGS.timeouts,
        },
        transport: &called,
        keys: &card::Fresh,
    };
    let exit = cli::run(
        &program,
        &words,
        std::io::stdin().lock(),
        &mut std::io::stdout(),
    )?;
    Ok(ExitCode::from(exit))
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
