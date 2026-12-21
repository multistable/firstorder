// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It hands its words, its rules, its judgements, its server and its input to the commands, and exits with the status that they answer.

mod cases;
mod policy;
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
        settings: serve::SETTINGS,
    };
    let exit = cli::run(
        &words,
        env!("CARGO_PKG_VERSION"),
        &cases::Recorded,
        &policy::Contexts,
        &server,
        std::io::stdin().lock(),
        &mut std::io::stdout(),
    )?;
    Ok(ExitCode::from(exit))
}
