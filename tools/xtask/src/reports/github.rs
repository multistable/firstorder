// SPDX-License-Identifier: Apache-2.0
//! Reads GitHub's workflow commands of an error, `::error <properties>::<message>`, as ruff, oxlint and vitest print them.

use super::Told;

/// What to do about a suppression that silences nothing, which oxlint says no fix for.
const SILENCES_NOTHING: &str = "correct the line, or take out the suppression that it is";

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
/// Ruff titles it `ruff (<code>)`, and says the place and the code again before the message, and its help after, on a line of its own. Oxlint titles it `<plugin>(<rule>)`, or `oxlint` where the fault is of no rule, such as a suppression that silences nothing, and says the place again before the message, which is read after the first `: `. Vitest titles it by the test, after the file and a space, by the file alone where it failed as a whole, and `Unhandled error` where no test caught the error.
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
    let at = Some((file.as_str(), property(",line=")?.parse().ok()?));
    let named = title.strip_suffix(')').and_then(|it| it.split_once('('));
    let (rule, before) = match (named, title.as_str()) {
        // Ruff says the code after the place and `: `, and the path may hold the code too, as a folder named for it does.
        (Some(("ruff ", code)), _) => (format!("ruff/{code}"), format!(": {code}")),
        // The page of the rule, and a suppression, know `react-perf` as `react_perf`.
        (Some((plugin, rule)), _) if !plugin.contains(' ') => (
            format!("oxlint/{}/{rule}", plugin.replace('-', "_")),
            ": ".to_owned(),
        ),
        (None, "oxlint") => (title.clone(), ": ".to_owned()),
        // Any other title is a test's.
        _ => return Some(Told::test(&title, at, text.lines().take(1))),
    };
    let (_, said) = text.split_once(before.as_str())?;
    // The help is the last line, where it opens with `help: ` after its indent. Every line before it is the message.
    let help = said
        .rsplit_once('\n')
        .and_then(|(message, last)| Some((message, last.trim_start().strip_prefix("help: ")?)));
    let (message, help) = help.unzip();
    let message = message.unwrap_or(said).trim_start_matches([':', ' ']);
    let help = help.or((rule == "oxlint").then_some(SILENCES_NOTHING));
    Some(Told::new(Some(rule), at, message, help))
}
