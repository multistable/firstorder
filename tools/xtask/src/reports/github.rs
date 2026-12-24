// SPDX-License-Identifier: Apache-2.0
//! Reads GitHub's workflow commands of an error, `::error <properties>::<message>`, as ruff, oxlint and vitest print them.

use super::Told;

/// What to do about a suppression that silences nothing, which oxlint says no fix for.
const SILENCES_NOTHING: &str = "correct the line, or take out the suppression that it is";

/// What to do about another fault of no rule, such as code that does not parse, which oxlint says no fix for, nor ruff where it names it `invalid-syntax`.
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
/// Ruff titles it `ruff (<code>)`, and says the place, from the folder that it ran in, and the code again before the message, and its help after, on a line of its own. Oxlint titles it `<plugin>(<rule>)`, or `oxlint` where the fault is of no rule, such as a suppression that silences nothing or code that does not parse, and says the place again before the message, as `<file>:<line>:<col>: `, which is taken off whole, so that a path that holds `: ` keeps the message. Vitest titles it by the test, after the file and a space, by the file alone where it failed as a whole, and `Unhandled error` where no test caught the error.
fn command(line: &str) -> Option<Told> {
    let (properties, text) = line.strip_prefix("::error ")?.split_once("::")?;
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
        // Ruff names the file in its message from where it ran, and not as in its properties.
        (Some(("ruff ", code)), _) => return Some(ruff(code, at, &text)),
        // The page of the rule, and a suppression, know `react-perf` as `react_perf`.
        (Some((plugin, rule)), _) if !plugin.contains(' ') => {
            (format!("oxlint/{}/{rule}", plugin.replace('-', "_")), None)
        }
        (None, "oxlint") if message.starts_with("Unused oxlint-disable directive") => {
            (title.clone(), Some(SILENCES_NOTHING))
        }
        (None, "oxlint") => (title.clone(), Some(OF_NO_RULE)),
        // Any other title is a test's.
        _ => return Some(Told::test(&title, at, text.lines().take(1))),
    };
    Some(Told::new(Some(rule), at, message, fix))
}

/// Reads ruff's message of the rule `code`: what follows the code, and the `: ` that its formatter puts after it, up to its help. The path before the code may hold the code too, as a folder named for it does. The help is the last line, where it opens with `help: ` after its indent; every line before it is the message. Code that does not parse, which ruff names `invalid-syntax` and gives no help, takes the fix of a fault of no rule.
fn ruff(code: &str, at: Option<(&str, u32)>, text: &str) -> Told {
    let said = text
        .split_once(&format!(": {code}"))
        .map_or(text, |(_, said)| said);
    let help = said
        .rsplit_once('\n')
        .and_then(|(message, last)| Some((message, last.trim_start().strip_prefix("help: ")?)));
    let (message, help) = help.unzip();
    let message = message.unwrap_or(said).trim_start_matches([':', ' ']);
    let help = help.or((code == "invalid-syntax").then_some(OF_NO_RULE));
    Told::new(Some(format!("ruff/{code}")), at, message, help)
}
