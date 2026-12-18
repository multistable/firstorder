// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It hands its words to the commands, and exits with the status that they answer.

use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's output"
)]
fn main() -> std::io::Result<ExitCode> {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    let exit = cli::run(&words, env!("CARGO_PKG_VERSION"), &mut std::io::stdout())?;
    Ok(ExitCode::from(exit))
}
