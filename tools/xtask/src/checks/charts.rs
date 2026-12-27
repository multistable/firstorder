// SPDX-License-Identifier: Apache-2.0
//! The charts of `charts/`, each held with no cluster: to `helm lint` (`lint`); to its schema of values, and to the values that it must refuse (`values`); to the rendered copy of what it renders with each file of its values, and each network policy of those rendered copies to the workload whose pods it selects (`rendered`); and each manifest of those rendered copies to the strict schema of its kind, kept for each version of Kubernetes under `tools/xtask/kubernetes/` (`manifests`).
//!
//! A chart is a folder of `charts/` that holds a `Chart.yaml`. Its files of values are `values.yaml`, and each file under `ci/values/` laid over it; the rendered copy of what it renders with one is kept under `ci/rendered/`, by that file's name. The values that it must refuse are the files under `ci/refused/`, each with the words that helm refuses it with, as the chart of <https://github.com/multistable/kinegraph> holds its own at 2fdf3e3c1b88459f20d4d8476f12de492f69b797, by The kinegraph Authors. The files under `ci/` are those that git lists, so that a file that git ignores is none of them.
//!
//! Helm runs with folders of this run's own for its cache, its settings and its data, and with no settings of a cluster, so that nothing of a person's own changes a verdict; and it reaches no network, since a chart here takes no other as a dependency.

mod network;
mod rendered;
mod values;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::asked::Charts;
use crate::checks::tree;
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::registry;
use crate::reports::{Report, Told};
use crate::tool::{Printed, Scratch, inside};

pub(crate) use rendered::write;

/// The folder of the charts, from the root.
const CHARTS: &str = "charts";

/// The folder of the kept schemas, from the root: one folder for each version of Kubernetes, and in it a file for each kind, by the name that kubeconform gives it.
const SCHEMAS: &str = "tools/xtask/kubernetes";

/// The name of a chart's own file of values.
const OWN: &str = "values.yaml";

/// What kubeconform reads each kind's schema from, below a version's folder.
const KIND: &str = "{{.ResourceKind}}{{.KindSuffix}}.json";

/// One chart.
pub(crate) struct Chart {
    /// Its folder, from the root.
    folder: String,
    /// The name of its folder, which a render gives its release.
    name: String,
}

/// One file of a chart's values, by its name: `values.yaml`, or one under `ci/values/`, laid over it.
struct Values {
    /// The name of its file, which its rendered copy takes.
    name: String,
    /// The file, from the root, where it is laid over `values.yaml`.
    over: Option<String>,
}

/// Whether a render holds the values to the chart's schema.
#[derive(Clone, Copy)]
enum Schema {
    /// It does, and refuses what the schema does not take.
    Held,
    /// It does not.
    Passed,
}

/// Helm, as the checks run it: with its own folders, of this run.
struct Helm {
    /// The folder of its cache, settings and data, which goes when the run ends.
    own: Scratch,
    /// The `PATH` that it runs with, the pinned tools first.
    path: OsString,
}

/// Returns a finding for each fault of a chart that `asked` holds.
pub(crate) fn check(root: &Path, asked: Charts) -> Result<Vec<Finding>, Failure> {
    let charts = charts(root)?;
    if charts.is_empty() {
        return Ok(Vec::new());
    }
    let path = pins::path(root)?;
    let helm = || Helm::new(root, path.clone());
    match asked {
        Charts::Lint => lint(root, &helm()?, &charts),
        Charts::Values => values::check(root, &helm()?, &charts),
        Charts::Rendered => rendered::check(root, &helm()?, &charts),
        Charts::Manifests => manifests(root, &path, &charts),
    }
}

/// Returns each chart, in the order of its name.
fn charts(root: &Path) -> Result<Vec<Chart>, Failure> {
    let named = folders(root, CHARTS)?.into_iter();
    let charts = named.filter(|name| root.join(CHARTS).join(name).join("Chart.yaml").is_file());
    let charts = charts.map(|name| Chart {
        folder: format!("{CHARTS}/{name}"),
        name,
    });
    Ok(charts.collect())
}

/// Returns the name of each folder in `folder`, from the root, in order; none where it is not there.
fn folders(root: &Path, folder: &str) -> Result<Vec<String>, Failure> {
    let mut names: Vec<String> = listed(root, folder)?
        .into_iter()
        .filter(|name| root.join(folder).join(name).is_dir())
        .collect();
    names.sort();
    Ok(names)
}

/// Returns the name of each file of `folder`, from the root, that the checks read: those named `<name>.yaml`, in lower case, as the rules of ast-grep read the rendered copies; in order, and none where it is not there.
fn yaml(root: &Path, folder: &str) -> Result<Vec<String>, Failure> {
    let (read, _) = files(root, folder)?;
    Ok(read)
}

/// Returns a finding's place and words for each file of `folder`, from the root, that the checks do not read, since it is not named `<name>.yaml`.
fn misnamed(root: &Path, folder: &str) -> Result<Vec<(String, String)>, Failure> {
    let (_, unread) = files(root, folder)?;
    let said = |name: String| {
        let what =
            format!("`{name}` is not named `<name>.yaml`, in lower case, so no check reads it");
        (format!("{folder}/{name}"), what)
    };
    Ok(unread.into_iter().map(said).collect())
}

/// Returns the names of the files of `folder`, from the root, as git lists them, in order: those named `<name>.yaml`, and the others. A file that git ignores is none of them, and nor is one in a folder below `folder`.
fn files(root: &Path, folder: &str) -> Result<(Vec<String>, Vec<String>), Failure> {
    let inside = format!("{folder}/");
    let listed = tree::files(root, &[&format!(":(literal){inside}")])?.files;
    let names = listed
        .iter()
        .filter_map(|file| file.strip_prefix(&inside))
        .filter(|name| !name.contains('/'))
        .map(str::to_owned);
    Ok(names.partition(|name| Path::new(name).extension() == Some(std::ffi::OsStr::new("yaml"))))
}

/// Returns the name of each entry of `folder`, from the root; none where it is not there.
fn listed(root: &Path, folder: &str) -> Result<Vec<String>, Failure> {
    let entries = match fs::read_dir(root.join(folder)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unread(folder, &error)),
    };
    entries
        .map(|entry| {
            let entry = entry.map_err(|error| unread(folder, &error))?;
            Ok(entry.file_name().to_string_lossy().into_owned())
        })
        .collect()
}

/// Returns the failure of a folder that cannot be read.
fn unread(folder: &str, error: &std::io::Error) -> Failure {
    let what = format!("`{folder}` cannot be read: {error}");
    Failure::new("xtask", &what, "see that it can be read")
}

impl Chart {
    /// Returns each file of its values, `values.yaml` first. A file under `ci/values/` named `values.yaml` is none, since its rendered copy would be that of the chart's own, and `named` refuses it.
    fn values(&self, root: &Path) -> Result<Vec<Values>, Failure> {
        let laid = format!("{}/ci/values", self.folder);
        let over = yaml(root, &laid)?.into_iter().filter(|name| name != OWN);
        let over = over.map(|name| Values {
            over: Some(format!("{laid}/{name}")),
            name,
        });
        let own = Values {
            name: OWN.to_owned(),
            over: None,
        };
        Ok(std::iter::once(own).chain(over).collect())
    }

    /// Returns a finding's place and words for each file under its `ci/values/` and `ci/rendered/` that the checks do not read: one not named `<name>.yaml`, and one under `ci/values/` named `values.yaml`.
    fn named(&self, root: &Path) -> Result<Vec<(String, String)>, Failure> {
        let laid = format!("{}/ci/values", self.folder);
        let mut found = misnamed(root, &laid)?;
        if yaml(root, &laid)?.iter().any(|name| name == OWN) {
            let what = format!(
                "it takes the name of the chart's own `{OWN}`, whose rendered copy is `ci/rendered/{OWN}`, so no check reads it"
            );
            found.push((format!("{laid}/{OWN}"), what));
        }
        found.extend(misnamed(root, &format!("{}/ci/rendered", self.folder))?);
        Ok(found)
    }
}

impl Values {
    /// Returns the file, from the root, that a finding of it names.
    fn file(&self, chart: &Chart) -> String {
        self.over
            .clone()
            .unwrap_or_else(|| format!("{}/{OWN}", chart.folder))
    }
}

impl Helm {
    /// Returns helm, with folders of its own, to run with `path`.
    fn new(root: &Path, path: OsString) -> Result<Self, Failure> {
        let own = Scratch::new(root, "helm").map_err(|error| {
            let what = format!("a folder of its own cannot be made under `target/xtask`: {error}");
            Failure::new(
                "helm",
                &what,
                "make `target/xtask` a folder that can be written to",
            )
        })?;
        Ok(Self { own, path })
    }

    /// Runs helm from `root` with `words`, and returns how it ended.
    fn run(&self, root: &Path, words: &[&str]) -> Result<Output, Failure> {
        let mut helm = Command::new("helm");
        inside(&mut helm, root);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("HELM_") {
                helm.env_remove(name);
            }
        }
        let own = self.own.path();
        helm.args(words)
            .current_dir(root)
            .env("PATH", &self.path)
            .env("HELM_CACHE_HOME", own.join("cache"))
            .env("HELM_CONFIG_HOME", own.join("config"))
            .env("HELM_DATA_HOME", own.join("data"))
            .env("KUBECONFIG", own.join("kubeconfig"))
            .env("NO_COLOR", "1")
            .stdin(Stdio::null());
        helm.output().map_err(|error| {
            let what = format!("`helm {}` did not start: {error}", words.join(" "));
            Failure::new("helm", &what, pins::INSTALL)
        })
    }

    /// Renders `chart` with `values`, its values held to its schema or not, and returns what it rendered, or helm's words where it refused.
    fn render(
        &self,
        root: &Path,
        (chart, values): (&Chart, &[&str]),
        schema: Schema,
    ) -> Result<Result<String, String>, Failure> {
        let mut words = vec![
            "template",
            &chart.name,
            &chart.folder,
            "--namespace",
            "default",
        ];
        match schema {
            Schema::Held => {}
            Schema::Passed => words.push("--skip-schema-validation"),
        }
        for file in values {
            words.extend(["--values", file]);
        }
        let ended = self.run(root, &words)?;
        let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Ok(if ended.status.success() {
            Ok(said(&ended.stdout))
        } else {
            Err(flat(&said(&ended.stderr)))
        })
    }
}

/// Returns what helm said of a refusal, on one line, without its `Error: `.
fn flat(said: &str) -> String {
    let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
    words.strip_prefix("Error: ").unwrap_or(&words).to_owned()
}

/// Returns a finding for each fault that `helm lint` names of a chart, with each file of its values. Its schema is held by `values`, so that a value that it does not take is one finding.
fn lint(root: &Path, helm: &Helm, charts: &[Chart]) -> Result<Vec<Finding>, Failure> {
    let mut found = Vec::new();
    for chart in charts {
        for values in chart.values(root)? {
            let mut words = vec!["lint", "--strict", "--skip-schema-validation", "--quiet"];
            words.push(&chart.folder);
            if let Some(over) = &values.over {
                words.extend(["--values", over]);
            }
            let ended = helm.run(root, &words)?;
            let told = read(Report::Helm, root, ("helm", &words), &ended)?;
            found.extend(told.into_iter().map(|told| said(told, "helm/lint", "")));
        }
    }
    Ok(found)
}

/// Returns a finding for each manifest of a rendered copy that the kept schema of its kind refuses, at any version, or that has no kept schema; each names the versions that refuse it.
fn manifests(root: &Path, path: &OsString, charts: &[Chart]) -> Result<Vec<Finding>, Failure> {
    let mut copies = Vec::new();
    for chart in charts {
        let kept = format!("{}/ci/rendered", chart.folder);
        copies.extend(
            yaml(root, &kept)?
                .into_iter()
                .map(|name| format!("{kept}/{name}")),
        );
    }
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let fix = registry::fix("CHART-003")?;
    let mut refused: BTreeMap<(String, u32, String), Vec<String>> = BTreeMap::new();
    for version in folders(root, SCHEMAS)? {
        let location = format!("{SCHEMAS}/{version}/{KIND}");
        let mut words = vec!["-strict", "-output", "json", "-schema-location", &location];
        words.extend(copies.iter().map(String::as_str));
        let mut kubeconform = Command::new("kubeconform");
        inside(&mut kubeconform, root);
        let ended = kubeconform
            .args(&words)
            .current_dir(root)
            .env("PATH", path)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| {
                let what = format!("it did not start: {error}");
                Failure::new("kubeconform", &what, pins::INSTALL)
            })?;
        for told in read(Report::Kubeconform, root, ("kubeconform", &words), &ended)? {
            let (file, line) = told.place.unwrap_or_default();
            let versions = refused.entry((file, line, told.message)).or_default();
            versions.push(version.clone());
        }
    }
    let found = refused
        .into_iter()
        .map(|((path, line, message), versions)| Finding {
            path,
            line,
            rule: "CHART-003".to_owned(),
            message: sentence(&format!("{message}, at {}", versions.join(", "))),
            fix: fix.clone(),
        });
    Ok(found.collect())
}

/// Returns what `program`, run with `words`, named in its report of the form `report`; or its failure, where it ended badly and named nothing that can be read.
fn read(
    report: Report,
    root: &Path,
    (program, words): (&str, &[&str]),
    ended: &Output,
) -> Result<Vec<Told>, Failure> {
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let (stdout, stderr) = (said(&ended.stdout), said(&ended.stderr));
    let last = stdout
        .lines()
        .chain(stderr.lines())
        .rfind(|line| !line.trim().is_empty());
    let what = format!(
        "`{program} {}` ended with {}, and named no fault that can be read. Its last line: {}",
        words.join(" "),
        ended.status,
        last.unwrap_or_default()
    );
    let printed = Printed {
        stdout,
        stderr,
        unread: Failure::new(
            program,
            &what,
            "run it as the finding says, and correct what stops it",
        ),
        code: ended.status.code(),
    };
    let told = report.read(root, &printed);
    if told.is_empty() && !ended.status.success() {
        return Err(printed.unread);
    }
    Ok(told)
}

/// Returns the finding of what a tool told, under `rule`, with `fix` where it gives none.
fn said(told: Told, rule: &str, fix: &str) -> Finding {
    let (path, line) = told.place.unwrap_or_else(|| (CHARTS.to_owned(), 1));
    Finding {
        path,
        line: line.max(1),
        rule: rule.to_owned(),
        message: sentence(&told.message),
        fix: sentence(told.fix.as_deref().unwrap_or(fix)),
    }
}
