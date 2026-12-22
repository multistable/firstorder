// SPDX-License-Identifier: Apache-2.0
//! The program `firstorder`. It makes its parts once, as one value, its version, its rules, its judgements, its server, what `dev read` asks, the transport of the card commands and their keys, and hands them, its words and its input to the commands, and exits with the status that they answer.

mod card;
mod cases;
mod policy;
mod read;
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
    let dev_read = read::OnGitHub {
        address: landing_infrastructure::ADDRESS,
        token: std::env::var_os(cli::FORGE_TOKEN_VARIABLE),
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
        dev_read: &dev_read,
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
