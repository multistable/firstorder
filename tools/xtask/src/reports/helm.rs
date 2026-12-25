// SPDX-License-Identifier: Apache-2.0
//! Reads what `helm lint` prints: for each chart a line `==> Linting <chart>`, and then a line for each fault, `[ERROR] <file>: <what>` or `[WARNING] <file>: <what>`, its file named from the chart's folder, and what is said on the lines below it that open with a tab. A line `[INFO]` is advice, and no fault.

use super::Told;

/// What to do about a fault that helm names, which it says no fix for.
const FIX: &str =
    "Mend the chart as helm says. `helm lint --strict <chart>` shows the whole report";

/// Returns each fault of each chart, named `helm/lint`, in its order.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    let mut told = Vec::new();
    let mut chart = "";
    let mut lines = stdout.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(linted) = line.strip_prefix("==> Linting ") {
            chart = linted.trim();
            continue;
        }
        let Some(fault) = ["[ERROR] ", "[WARNING] "]
            .iter()
            .find_map(|level| line.strip_prefix(level))
        else {
            continue;
        };
        let mut said = fault.to_owned();
        while let Some(more) = lines.next_if(|next| next.starts_with('\t')) {
            said = format!("{said} {}", more.trim());
        }
        let (file, what) = said.split_once(": ").unwrap_or(("", &said));
        let (path, line) = placed(chart, file, what);
        let at = Some((path.as_str(), line));
        told.push(Told::new(Some("helm/lint".to_owned()), at, what, Some(FIX)));
    }
    told
}

/// Returns the place of a fault of the file `file` of `chart`: the file that a template's parse error names, as `(<chart's name>/<file>:<line>)`, where it names one; else the line of YAML that it names, as `yaml: line <line>:`, in that file; else the file's first line, or the chart's folder where the fault is of no file.
fn placed(chart: &str, file: &str, what: &str) -> (String, u32) {
    let parsed = what.split_once('(').and_then(|(_, rest)| {
        let (within, _) = rest.split_once(')')?;
        let (named, line) = within.rsplit_once(':')?;
        let (_, file) = named.split_once('/')?;
        Some((file.to_owned(), line.parse().ok()?))
    });
    let yaml = what
        .split_once("yaml: line ")
        .and_then(|(_, rest)| rest.split(':').next()?.parse().ok());
    let (file, line) = parsed.unwrap_or_else(|| (file.to_owned(), yaml.unwrap_or(1)));
    match file.as_str() {
        "" => (chart.to_owned(), 1),
        file => (format!("{chart}/{file}"), line),
    }
}
