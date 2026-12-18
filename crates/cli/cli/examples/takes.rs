// SPDX-License-Identifier: Apache-2.0
//! Answers, for each line on standard input, whether the program takes it: the words that a caller types after the program's name. `cargo xtask guides` runs it, to hold each `firstorder …` line that a guide quotes to the program's own commands (`GUIDE-008`).
//!
//! Each answer is one line, in the order of the lines asked: `yes`, or `no` and why. Today a line is taken where its words name a command of [`firstorder_cli::COMMANDS`]; when the commands take flags and values, the same answer holds them.

use std::io::{self, BufRead, Write};

use firstorder_cli::COMMANDS;

#[expect(
    clippy::disallowed_methods,
    reason = "this program's answers are read by `cargo xtask guides`"
)]
fn main() -> io::Result<()> {
    answer(io::stdin().lock(), &mut io::stdout().lock())
}

/// Writes to `out` one answer for each line of `asked`, in their order.
fn answer(asked: impl BufRead, out: &mut impl Write) -> io::Result<()> {
    for line in asked.lines() {
        let line = line?;
        let words: Vec<&str> = line.split_whitespace().collect();
        let taken = COMMANDS
            .iter()
            .any(|command| command.words.split(' ').eq(words.iter().copied()));
        if taken {
            writeln!(out, "yes")?;
        } else {
            let all: Vec<&str> = COMMANDS.iter().map(|command| command.words).collect();
            writeln!(
                out,
                "no `{}` is no command: the commands are `{}`",
                words.join(" "),
                all.join("`, `")
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{COMMANDS, answer};

    /// Each line asked has one answer, in its order: a command of the list is taken, and another is not, with why.
    ///
    /// Scenario: the words of each command of `COMMANDS`, then `nosuch`, then the first command with a word after it, are asked at once.
    ///
    /// Expected behavior:
    /// - one line for each line asked: `yes` for each command, and `no` for the other two, naming the words and the commands.
    #[test]
    fn each_line_has_one_answer() {
        let first = COMMANDS.first().map(|command| command.words).unwrap();
        let mut asked: Vec<String> = COMMANDS
            .iter()
            .map(|command| command.words.to_owned())
            .collect();
        asked.extend(["nosuch".to_owned(), format!("{first} more")]);
        let mut out = Vec::new();
        answer(asked.join("\n").as_bytes(), &mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), asked.len(), "{said}");
        let (taken, refused) = lines.split_at(COMMANDS.len());
        assert!(taken.iter().all(|line| *line == "yes"), "{said}");
        assert!(
            refused[0].starts_with("no `nosuch` is no command: the commands are `"),
            "{said}"
        );
        assert!(
            refused[1].starts_with(&format!("no `{first} more` is no command")),
            "{said}"
        );
        assert!(refused[0].contains(&format!("`{first}`")), "{said}");
    }
}
