// SPDX-License-Identifier: Apache-2.0
//! The rendered copies of what each chart renders, one under `ci/rendered/` for each file of its values, by that file's name (CHART-004), which `cargo xtask charts rendered --write` writes; and each network policy of each kept copy, held to the workload whose pods it selects, or to the namespace that the chart makes for pods of another's making, every one of which it selects (CHART-007, `network`). A rendered copy is what helm renders with the schema passed, so that a value that the schema does not take is one finding, `values`'. A file of values that helm does not render with, by a value that a template asks for by `required` or `fail` or by a template that breaks, is a finding here, at that file, with helm's words: `helm lint` passes the first two with a warning.

use std::path::Path;

use super::{Chart, Helm, Schema, charts, network, yaml};
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::registry;
use crate::tool::unreadable;

/// The rule.
const RULE: &str = "CHART-004";

/// Returns a finding for each file under `ci/values/` and `ci/rendered/` that is not named as the checks read it, for each file of values that the chart does not render with, for each rendered copy that is not what its chart renders now, for each file of values whose rendered copy is not kept, and for each rendered copy that no file of values renders.
pub(super) fn check(root: &Path, helm: &Helm, charts: &[Chart]) -> Result<Vec<Finding>, Failure> {
    let fix = registry::fix(RULE)?;
    let networked = registry::fix(network::RULE)?;
    let finding = |path: String, line: u32, message: String| Finding {
        path,
        line,
        rule: RULE.to_owned(),
        message: sentence(&message),
        fix: fix.clone(),
    };
    let mut found = Vec::new();
    for chart in charts {
        let all = chart.values(root)?;
        let kept = format!("{}/ci/rendered", chart.folder);
        let copies = yaml(root, &kept)?;
        for (path, what) in chart.named(root)? {
            found.push(finding(path, 1, what));
        }
        for values in &all {
            let copy = format!("{kept}/{}", values.name);
            // A copy is kept where git lists it, so that one that git ignores is none, as in a clone. It is read before helm runs, which reads each file of the chart that its `.helmignore` does not leave out, and would tell such a copy that cannot be read as a fault of the values.
            let was = if copies.contains(&values.name) {
                let was = std::fs::read_to_string(root.join(&copy));
                Some(was.map_err(|error| unreadable(&copy, &error))?)
            } else {
                None
            };
            let now = match rendered(root, helm, chart, values.over.as_deref())? {
                Ok(now) => now,
                Err(said) => {
                    let what = format!("helm does not render the chart with it: {said}");
                    found.push(finding(values.file(chart), 1, what));
                    continue;
                }
            };
            let Some(was) = was else {
                let what = format!(
                    "the chart keeps no rendered copy of what it renders with `{}`",
                    values.file(chart)
                );
                found.push(finding(copy, 1, what));
                continue;
            };
            // The kept bytes, which this check holds to what the chart renders now.
            found.extend(network::check(&copy, &was, &networked));
            if let Some((line, what)) = differs(&was, &now) {
                let what = format!(
                    "what the chart renders with `{}` is not its rendered copy here: {what}",
                    values.file(chart)
                );
                found.push(finding(copy, line, what));
            }
        }
        for name in copies {
            if !all.iter().any(|values| values.name == name) {
                let what = format!(
                    "no file of the chart's values is named `{name}`, so no render keeps this rendered copy true"
                );
                found.push(finding(format!("{kept}/{name}"), 1, what));
            }
        }
    }
    Ok(found)
}

/// Writes the rendered copy of what each chart renders with each file of its values, and returns a line for each that it wrote, or the failure of a file of values that helm does not render.
pub(crate) fn write(root: &Path) -> Result<String, Failure> {
    let charts = charts(root)?;
    if charts.is_empty() {
        return Ok(String::new());
    }
    let helm = Helm::new(root, pins::path(root, &[])?)?;
    let mut written = String::new();
    for chart in &charts {
        let kept = format!("{}/ci/rendered", chart.folder);
        for values in chart.values(root)? {
            let now = rendered(root, &helm, chart, values.over.as_deref())?.map_err(|said| {
                let what = format!(
                    "helm does not render `{}` with `{}`: {said}",
                    chart.folder,
                    values.file(chart)
                );
                Failure::new(
                    "helm",
                    &what,
                    "mend the chart or the file of values as helm says, and write the rendered copies again",
                )
            })?;
            let copy = format!("{kept}/{}", values.name);
            let wrote = std::fs::create_dir_all(root.join(&kept))
                .and_then(|()| std::fs::write(root.join(&copy), now));
            wrote.map_err(|error| {
                let what = format!("`{copy}` cannot be written: {error}");
                Failure::new("xtask", &what, "see that the folder can be written to")
            })?;
            written.push_str("wrote ");
            written.push_str(&copy);
            written.push('\n');
        }
    }
    Ok(written)
}

/// Returns what `chart` renders now with `over` laid over its values, with the schema passed, or helm's words where it does not render it.
fn rendered(
    root: &Path,
    helm: &Helm,
    chart: &Chart,
    over: Option<&str>,
) -> Result<Result<String, String>, Failure> {
    let over: Vec<&str> = over.into_iter().collect();
    helm.render(root, (chart, &over), Schema::Passed)
}

/// Returns the first line at which `now` differs from `was`, from 1, with what each holds there; or none where they are the same.
fn differs(was: &str, now: &str) -> Option<(u32, String)> {
    if was == now {
        return None;
    }
    let (mut was, mut now) = (was.split('\n'), now.split('\n'));
    let mut line = 1;
    loop {
        match (was.next(), now.next()) {
            (Some(kept), Some(made)) if kept == made => line += 1,
            (kept, made) => {
                let said = |text: Option<&str>| {
                    text.map_or_else(|| "nothing".to_owned(), |text| format!("`{}`", text.trim()))
                };
                return Some((
                    line,
                    format!(
                        "it keeps {}, and the chart renders {}",
                        said(kept),
                        said(made)
                    ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Where a rendered copy differs from what is rendered now.

    use super::differs;

    /// The first line that differs is named, with what each holds there, and a rendered copy that ends sooner keeps nothing there.
    ///
    /// Scenario: a rendered copy that is the same, one whose third line differs, and one that ends a line before what is rendered, with no line break at its end.
    ///
    /// Expected behavior:
    /// - the first is no difference;
    /// - the second differs at its third line, with both lines;
    /// - the third differs at the line that it lacks, where it keeps nothing.
    #[test]
    fn the_first_line_that_differs_is_named() {
        let now = "a\nb\nc";

        let same = differs(now, now);
        let third = differs("a\nb\nd", now);
        let shorter = differs("a\nb", now);

        assert_eq!(same, None);
        assert_eq!(
            third,
            Some((3, "it keeps `d`, and the chart renders `c`".to_owned()))
        );
        assert_eq!(
            shorter,
            Some((3, "it keeps nothing, and the chart renders `c`".to_owned()))
        );
    }
}
