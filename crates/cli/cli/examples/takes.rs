// SPDX-License-Identifier: Apache-2.0
//! Answers, for each line on standard input, whether the program takes it: the words that a caller types after the program's name. `cargo xtask guides` runs it, to hold each `firstorder …` line that a guide quotes to the program's own commands (`GUIDE-008`).
//!
//! Each answer is one line, in the order of the lines asked: `yes`, or `no` and why. A line is taken where the program's own reading of words takes it, [`firstorder_cli::takes`]: the words of a command of [`firstorder_cli::COMMANDS`], and after them what that command takes, as `policy check` takes one folder; or no word, or a group's words, and after them at most `--detail full`, as the program's listing and a group's are asked.

use std::ffi::OsString;
use std::io::{self, BufRead, Write};

use firstorder_cli::{COMMANDS, takes};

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
        let asked: Vec<OsString> = words.iter().map(OsString::from).collect();
        if takes(&asked) {
            writeln!(out, "yes")?;
        } else {
            let all: Vec<&str> = COMMANDS.iter().map(|command| command.words).collect();
            writeln!(
                out,
                "no `{}` is no command, or gives one what it does not take: the commands are `{}`",
                words.join(" "),
                all.join("`, `")
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use firstorder_cli::COMMANDS;

    use super::answer;

    /// Each line asked has one answer, in its order: a command of the list with what it takes is taken, and another line is not, with why.
    ///
    /// Scenario: `describe`, `dev cases`, `dev read` with a pull, `policy check <folder>`, the group `dev` alone and with `--detail full`, and no word are asked at once, then `nosuch`, `describe more`, `dev read` with no pull, `policy check` with no folder and `policy check` with two.
    ///
    /// Expected behavior:
    /// - the list holds the four commands above, and `serve`;
    /// - one line for each line asked: `yes` for the first seven, and `no` for the other five, naming the words and each command of the list, so that a command listed later changes nothing here.
    #[test]
    fn each_line_has_one_answer() {
        let asked = [
            "describe",
            "dev cases",
            "dev read multistable/firstorder#12",
            "policy check <folder>",
            "dev",
            "dev --detail full",
            "",
            "nosuch",
            "describe more",
            "dev read",
            "policy check",
            "policy check one two",
        ];
        let mut out = Vec::new();
        answer(asked.join("\n").as_bytes(), &mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), asked.len(), "{said}");
        let (taken, refused) = lines.split_at(7);
        assert_eq!(taken, ["yes"; 7], "{said}");
        let commands: Vec<&str> = COMMANDS.iter().map(|command| command.words).collect();
        for command in ["describe", "dev cases", "dev read", "policy check", "serve"] {
            assert!(commands.contains(&command), "{command}");
        }
        for (line, words) in refused.iter().zip(&asked[7..]) {
            let why = format!(
                "no `{words}` is no command, or gives one what it does not take: the commands are `{}`",
                commands.join("`, `")
            );
            assert_eq!(*line, why, "{said}");
        }
    }
}
