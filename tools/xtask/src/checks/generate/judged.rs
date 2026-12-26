// SPDX-License-Identifier: Apache-2.0
//! The rule files of perch's that `gen` writes from the judged rules of `rules.toml`, one from each scope. Each is JSON, which YAML takes, under two lines of comment, so that no writer of YAML is needed; perch reads it by its name, which ends in `.yaml`.

use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::Path;

use serde::Serialize;

use crate::finding::Failure;
use crate::registry::judged::{FOLDER, Scope, names};
use crate::registry::{self, Entry};

/// The probability, in percent, over which perch reports a break. It is the one floor of every judged rule: a rule that reports what is right is worded again, and its floor stays.
const FLOOR: u8 = 70;

/// The comment that opens each file: its licence, and what writes it.
const HEAD: &str = "# SPDX-License-Identifier: Apache-2.0\n# Written by `cargo xtask gen` from `tools/xtask/rules.toml`, and never by hand.\n";

/// One rule of perch's, with perch's names for its fields.
#[derive(Serialize)]
struct Rule<'a> {
    /// The name that a report carries.
    name: String,
    /// What is judged, and what the model is shown.
    #[serde(flatten)]
    scope: &'a Scope,
    /// The floor.
    min: u8,
    /// Whether a break fails perch's run.
    gate: bool,
    /// What the model is asked, word for word.
    ensure: &'a str,
}

/// How an entry of the folder differs from what the rules write.
pub(super) enum Stale {
    /// A file that is missing or differs, and the text that it holds once it is written.
    Differs(String),
    /// A file that no judged rule writes, or a link, which `gen` removes.
    Stray,
    /// A folder, which `gen` never removes.
    Folder,
}

/// Returns each file that the judged rules among `rules` write, by its path from the root, with its text.
pub(super) fn files(rules: &[(String, Entry)]) -> serde_json::Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    for (id, entry) in rules {
        let named = names(id, &entry.judged).into_iter().zip(&entry.judged);
        for ((name, scope), path) in named.zip(&entry.held) {
            let rule = Rule {
                name,
                scope,
                min: FLOOR,
                gate: false,
                ensure: &entry.rule,
            };
            let text = serde_json::to_string_pretty(&[rule])?;
            files.insert(path.clone(), format!("{HEAD}{text}\n"));
        }
    }
    Ok(files)
}

/// Returns each path of the folder under `root` that is not what the judged rules write now, in order, with how it differs. A link is never followed.
pub(super) fn stale(root: &Path) -> Result<Vec<(String, Stale)>, Failure> {
    let mut files = registry::rules()
        .map_err(|error| error.to_string())
        .and_then(|rules| files(&rules).map_err(|error| error.to_string()))
        .map_err(|why| {
            let what = format!("the judged rules cannot be written: {why}");
            Failure::new("xtask", &what, "correct `tools/xtask/rules.toml`")
        })?;
    let mut stale = Vec::new();
    for (path, kind) in entries(root).map_err(|error| fails(FOLDER, &error))? {
        if kind.is_dir() {
            files.remove(&path);
            stale.push((path, Stale::Folder));
        } else if !kind.is_file() {
            // A link at a name that a rule writes: the file is written once the link is gone.
            let text = files.remove(&path);
            stale.push((path, text.map_or(Stale::Stray, Stale::Differs)));
        } else if let Some(text) = files.remove(&path) {
            let held = std::fs::read(root.join(&path)).map_err(|error| fails(&path, &error))?;
            if held != text.as_bytes() {
                stale.push((path, Stale::Differs(text)));
            }
        } else {
            stale.push((path, Stale::Stray));
        }
    }
    let missing = files.into_iter();
    stale.extend(missing.map(|(path, text)| (path, Stale::Differs(text))));
    stale.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(stale)
}

/// Writes each file that the judged rules write, and removes each file and link that they do not. Returns a line for each, `wrote <path>` or `removed <path>`, and `stale <path>: <what to do>` for each folder, which it leaves.
pub(super) fn write(root: &Path) -> Result<String, Failure> {
    let mut said = Vec::new();
    for (path, how) in stale(root)? {
        let place = root.join(&path);
        let failed = |error: io::Error| fails(&path, &error);
        said.push(match how {
            Stale::Differs(text) => {
                std::fs::create_dir_all(root.join(FOLDER)).map_err(failed)?;
                // What stands there goes first: a write would follow a link.
                match std::fs::remove_file(&place) {
                    Err(error) if error.kind() != ErrorKind::NotFound => return Err(failed(error)),
                    Ok(()) | Err(_) => {}
                }
                std::fs::write(&place, text).map_err(failed)?;
                format!("wrote {path}\n")
            }
            Stale::Stray => {
                std::fs::remove_file(&place).map_err(failed)?;
                format!("removed {path}\n")
            }
            Stale::Folder => format!(
                "stale {path}: remove the folder, which no judged rule writes, and commit what it changes\n"
            ),
        });
    }
    Ok(said.concat())
}

/// Returns each entry of the folder, by its path from the root, with what it is; none where the folder is not there.
fn entries(root: &Path) -> io::Result<Vec<(String, std::fs::FileType)>> {
    let listed = match std::fs::read_dir(root.join(FOLDER)) {
        Ok(listed) => listed,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    listed
        .map(|entry| {
            let entry = entry?;
            let name = entry.file_name();
            let path = format!("{FOLDER}{}", name.to_string_lossy());
            Ok((path, entry.file_type()?))
        })
        .collect()
}

/// Returns the failure of a file or a folder that cannot be read or written.
fn fails(path: &str, error: &io::Error) -> Failure {
    let what = format!("`{path}` cannot be read or written: {error}");
    Failure::new("xtask", &what, "let the checkout's owner read and write it")
}

#[cfg(test)]
mod tests {
    use super::files;
    use crate::registry;

    /// A judged rule's sentence is what perch is told to ask, as advice, in one file for each scope.
    ///
    /// Scenario: a list of a rule that a file holds; of a judged rule with one scope, whose sentence holds a quote and a colon; and of a judged rule with two scopes, each with a page.
    ///
    /// Expected behavior:
    /// - the first writes no file;
    /// - each scope of the others writes one, by its name, whole as it is given here: the licence, what writes it, and perch's rule with its floor of 70, no gate, and the sentence;
    /// - no other file is written.
    #[test]
    fn a_judged_rule_writes_perch_s_rule_from_each_scope() {
        let rest = "because = \"so\"\nfix = \"Do.\"\ncase = \"c\"\n";
        let list = format!(
            "[ONE-001]\nrule = \"It holds.\"\nheld = [\"a.rs\"]\n{rest}\n[ONE-002]\nrule = 'It says \"a\": b.'\n{rest}\n[[ONE-002.judged]]\neach = \"test\"\nsees = \"calls\"\nwhere = \"{{a,b}}\"\n[TWO-001]\nrule = \"It is so.\"\n{rest}\n[[TWO-001.judged]]\neach = \"file\"\nwhere = \"a\"\ncontext = \"docs/a.md\"\n[[TWO-001.judged]]\neach = \"file\"\nwhere = \"b\"\ncontext = \"docs/b.md\"\n"
        );
        let head = "# SPDX-License-Identifier: Apache-2.0\n# Written by `cargo xtask gen` from `tools/xtask/rules.toml`, and never by hand.\n";
        let one = r#"[
  {
    "name": "ONE-002",
    "each": "test",
    "where": "{a,b}",
    "sees": "calls",
    "min": 70,
    "gate": false,
    "ensure": "It says \"a\": b."
  }
]
"#;
        let two = |page: &str| {
            format!(
                "[\n  {{\n    \"name\": \"TWO-001.{page}\",\n    \"each\": \"file\",\n    \"where\": \"{page}\",\n    \"context\": \"docs/{page}.md\",\n    \"min\": 70,\n    \"gate\": false,\n    \"ensure\": \"It is so.\"\n  }}\n]\n"
            )
        };

        let written = files(&registry::read(&list).unwrap()).unwrap();

        let expected = [
            (".perch/rules/ONE-002.yaml", format!("{head}{one}")),
            (".perch/rules/TWO-001.a.yaml", format!("{head}{}", two("a"))),
            (".perch/rules/TWO-001.b.yaml", format!("{head}{}", two("b"))),
        ];
        let expected = expected.map(|(path, text)| (path.to_owned(), text));
        assert_eq!(written.into_iter().collect::<Vec<_>>(), expected);
    }
}
