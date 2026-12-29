// SPDX-License-Identifier: Apache-2.0
//! Reads GitHub's workflow commands of an error, `::error <properties>::<message>`, as ruff, ty, oxlint, vitest and the design system's own programs print them.

use std::iter;

use super::Told;

/// What to do about a suppression that silences nothing, which oxlint says no fix for.
const SILENCES_NOTHING: &str = "correct the line, or take out the suppression that it is";

/// What to do about another fault of no rule, such as code that does not parse, which oxlint says no fix for, nor ruff and ty where they name it `invalid-syntax`.
const OF_NO_RULE: &str = "correct the code where the message points, as it says";

/// Returns each error that the tool printed, in its order.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    stdout.lines().filter_map(command).collect()
}

/// Returns `text` as it was before GitHub's form escaped it. The percent sign comes last, so that what it gives is not read again.
fn plain(text: &str) -> String {
    let text = text.replace("%0D", "\r").replace("%0A", "\n");
    let text = text.replace("%3A", ":").replace("%2C", ",");
    text.replace("%25", "%")
}

/// Reads the workflow command of an error.
///
/// Ruff titles it `ruff (<code>)`, and ty `ty (<code>)`, and each says the place, from the folder that it ran in, and the code again before the message, and its help after, on a line of its own. Oxlint titles it `<plugin>(<rule>)`, or `oxlint` where the fault is of no rule, such as a suppression that silences nothing or code that does not parse, and says the place again before the message, as `<file>:<line>:<col>: `, which is taken off whole, so that a path that holds `: ` keeps the message. Vitest titles it by the test, after the file and a space, by the file alone where it failed as a whole, and `Unhandled error` where no test caught the error. A program of `ui/tools/` titles it by a word of its own, such as `stale`, with no space and no dot, which no title of vitest's is, and gives its help on the last line: the rule is `ui/<word>`.
///
/// The command opens the line, or stands behind pnpm's prefix, as [`passed_on`] reads it.
fn command(line: &str) -> Option<Told> {
    let error = line.strip_prefix("::error ").or_else(|| passed_on(line))?;
    let (properties, text) = error.split_once("::")?;
    let properties = format!(",{properties}");
    // A value ends where the next name begins, and a path that holds a comma and then one of these names is cut there.
    let property = |name: &str| {
        let (_, value) = properties.split_once(name)?;
        let names = [",title=", ",file=", ",line=", ",col", ",end"];
        let cut = names.iter().fold(value, |value, name| {
            value.split_once(name).map_or(value, |(before, _)| before)
        });
        Some(plain(cut))
    };
    let (title, file, text) = (property(",title=")?, property(",file=")?, plain(text));
    let line = property(",line=")?;
    let at = Some((file.as_str(), line.parse().ok()?));
    let named = title.strip_suffix(')').and_then(|it| it.split_once('('));
    // Vitest names no column, and says no place before its message.
    let place = property(",col=").map(|col| format!("{file}:{line}:{col}: "));
    let message = place.and_then(|it| text.strip_prefix(&it)).unwrap_or(&text);
    let (rule, fix) = match (named, title.as_str()) {
        // Both name the file in their message from where they ran, and not as in its properties.
        (Some((tool @ ("ruff " | "ty "), code)), _) => {
            return Some(python(tool.trim_end(), code, at, &text));
        }
        // The page of the rule, and a suppression, know `react-perf` as `react_perf`.
        (Some((plugin, rule)), _) if !plugin.contains(' ') => {
            (format!("oxlint/{}/{rule}", plugin.replace('-', "_")), None)
        }
        (None, "oxlint") if message.starts_with("Unused oxlint-disable directive") => {
            (title.clone(), Some(SILENCES_NOTHING))
        }
        (None, "oxlint") => (title.clone(), Some(OF_NO_RULE)),
        (None, word) if !word.contains([' ', '.']) => {
            let (message, help) = helped(&text);
            return Some(Told::new(Some(format!("ui/{word}")), at, message, help));
        }
        // Any other title is a test's.
        _ => return Some(Told::test(&title, at, text.lines().take(1))),
    };
    Some(Told::new(Some(rule), at, message, fix))
}

/// Returns what follows `::error ` in a line that `pnpm --recursive run` passed on from one of several packages. pnpm opens each such line with the package's folder, from where pnpm ran, a space, the script's name and `: `, as in `packages/kit test: `. So the command is read only behind two words parted by one space, and a folder or a script whose name holds a space is not read.
fn passed_on(line: &str) -> Option<&str> {
    let (prefix, error) = line.split_once(": ::error ")?;
    let (folder, script) = prefix.split_once(' ')?;
    let are_words = !folder.is_empty() && !script.is_empty() && !script.contains(' ');
    are_words.then_some(error)
}

/// Parts what a tool said into its message and its help: the help is the last line, where it opens with `help: ` after its indent, and every line before it is the message. Where the last line opens otherwise, all of it is the message.
fn helped(said: &str) -> (&str, Option<&str>) {
    said.rsplit_once('\n')
        .and_then(|(message, last)| Some((message, last.trim_start().strip_prefix("help: ")?)))
        .map_or((said, None), |(message, help)| (message, Some(help)))
}

/// Reads the message of the rule `code` of `tool`, ruff or ty. Each opens it with the place, a path that the property `file` ends with and then `:<line>:<col>: `, and the code, and ty and ruff's formatter put `: ` after the code: all of that is taken off, so that a path that holds the code, as a folder named for it does, or `: ` and the code, keeps the message. A message whose place is not so is kept whole. Its help is on the last line, as [`helped`] reads it. Code that does not parse, which both name `invalid-syntax` and give no help, takes the fix of a fault of no rule.
fn python(tool: &str, code: &str, at: Option<(&str, u32)>, text: &str) -> Told {
    let from_column = at.and_then(|(file, line)| {
        let line = format!(":{line}:");
        // Each path that `file` ends with, from the whole to its last name.
        let ends = file
            .match_indices('/')
            .filter_map(|(cut, _)| file.get(cut + 1..));
        let mut paths = iter::once(file).chain(ends);
        paths.find_map(|path| text.strip_prefix(path)?.strip_prefix(&*line))
    });
    let said = from_column.map_or(text, |after| {
        let after = after.trim_start_matches(|digit: char| digit.is_ascii_digit());
        let after = after.strip_prefix(": ").unwrap_or(after);
        after.strip_prefix(code).unwrap_or(after)
    });
    let (message, help) = helped(said);
    let message = message.trim_start_matches([':', ' ']);
    let help = help.or((code == "invalid-syntax").then_some(OF_NO_RULE));
    Told::new(Some(format!("{tool}/{code}")), at, message, help)
}
