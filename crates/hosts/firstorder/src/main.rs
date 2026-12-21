// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It makes its parts once, as one value, its version, its rules, its judgements and its server, and hands them, its words and its input to the commands, and exits with the status that they answer.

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
    let program = cli::Program {
        version: env!("CARGO_PKG_VERSION"),
        rules: &cases::Recorded,
        judgements: &policy::Contexts,
        serve: &server,
    };
    let exit = cli::run(
        &program,
        &words,
        std::io::stdin().lock(),
        &mut std::io::stdout(),
    )?;
    Ok(ExitCode::from(exit))
}
