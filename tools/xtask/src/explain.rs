// SPDX-License-Identifier: Apache-2.0
//! `explain`: what a rule holds, why, and what to do. A rule of ours is printed from the list of them, and a design rule from the design system's index, in the one form of a finding; another tool's is pointed to the tool's own page.
//!
//! The answer's form is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::UNJUDGED;
use crate::checks::tree;
use crate::finding::{Failure, Finding, Form, sentence};
use crate::members;
use crate::registry::design::{self, INDEX};
use crate::registry::judged::{self, Scope};
use crate::registry::{self, Entry};
use crate::tool::{CORRECT, malformed};

/// Each tool's prefix of a rule's name in a finding, and where the tool explains `{rule}`. The first that fits counts. The last two are the names of a fault that the tool gives none.
const TOOLS: [(&str, &str); 22] = [
    (
        "betterleaks/",
        "`{rule}` is a rule of https://github.com/betterleaks/betterleaks/blob/main/config/betterleaks.toml",
    ),
    (
        "cargo/",
        "https://doc.rust-lang.org/cargo/reference/lints.html#{rule}",
    ),
    (
        "cargo-deny/",
        "https://embarkstudios.github.io/cargo-deny/checks/index.html, and `deny.toml` holds the policy",
    ),
    (
        "clippy/",
        "https://rust-lang.github.io/rust-clippy/stable/index.html#{rule}",
    ),
    (
        "helm/",
        "https://helm.sh/docs/helm/helm_lint/, which says what `helm lint --strict` holds a chart to: the message names what it refused, and where",
    ),
    (
        "terraform/",
        "https://developer.hashicorp.com/terraform/cli/commands/{rule}, which says what `terraform {rule}` holds a module to: the message names what it refused, and where",
    ),
    (
        "tflint/",
        "https://github.com/terraform-linters/tflint-ruleset-terraform/blob/main/docs/rules/{rule}.md, which shows an example; `tools/xtask/tflint.hcl` says which rules hold",
    ),
    (
        "tflint",
        "https://github.com/terraform-linters/tflint/blob/master/docs/user-guide/config.md: tflint could not read the module or its settings, and the message names what, and where",
    ),
    (
        "oxlint/",
        "https://oxc.rs/docs/guide/usage/linter/rules/{rule}.html, which shows an example; `.oxlintrc.jsonc` says which rules hold, and why",
    ),
    (
        "oxlint",
        "https://oxc.rs/docs/guide/usage/linter/rules.html: a suppression silences nothing where no rule meets its line",
    ),
    (
        "ruff/unformatted",
        "ruff's formatter lays the file out otherwise: `uv run --directory python --locked ruff format` lays out every file under `python/` as the settings of `python/pyproject.toml` ask, and the same with `--config pyproject.toml ../packaging` every file under `packaging/`",
    ),
    (
        "ruff/invalid-syntax",
        "ruff could not read the file as Python: the message names what did not parse, and where",
    ),
    (
        "ruff/",
        "`uv run --directory python --locked ruff rule {rule}` says what the rule asks, and why; `python/pyproject.toml` says which rules hold",
    ),
    (
        "tsc/",
        "https://www.typescriptlang.org/tsconfig/, for what `tsconfig.base.json` asks of the compiler: the message of `{rule}` says what does not agree",
    ),
    (
        "ty/invalid-syntax",
        "ty could not read the file as Python: the message names what did not parse, and where",
    ),
    (
        "ty/",
        "`uv run --directory python --locked ty explain rule {rule}` says what the rule asks, and why; `python/pyproject.toml` makes every rule of ty's an error",
    ),
    (
        "ui/",
        "`{rule}` is a word of the design system's own programs, in `ui/tools/`: `stale` is a file that its sources write otherwise, `refused` a source, or a board's CSS, that a program does not take, for the reason that the message gives, and a word that opens with `board-` breaks the design rule that names it in `ui/design-system/canvases/drawing.md`",
    ),
    (
        "rustc/E",
        "https://doc.rust-lang.org/error_codes/E{rule}.html",
    ),
    (
        "rustc/",
        "https://doc.rust-lang.org/rustc/lints/listing/index.html, under `{rule}`",
    ),
    (
        "rustdoc/",
        "https://doc.rust-lang.org/rustdoc/lints.html#{rule}",
    ),
    (
        "rustc",
        "https://doc.rust-lang.org/reference/, which says what the compiler reads: its message names what it could not",
    ),
    (
        "cargo",
        "https://doc.rust-lang.org/cargo/reference/manifest.html, which says what a manifest holds: the message names what it could not read",
    ),
];

/// Prints what `asked`, as a finding names it, holds and how to mend it, or every rule of ours where it is none. Returns the exit: 0, or 2 for a rule that nothing names.
pub(crate) fn run(
    asked: Option<&str>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let rules = match registry::rules() {
        Ok(rules) => rules,
        Err(error) => {
            let failure = malformed(registry::FILE, &error, CORRECT);
            return writeln!(err, "{}", failure.print(Form::Text)).map(|()| UNJUDGED);
        }
    };
    let Some(asked) = asked else {
        for (id, entry) in &rules {
            writeln!(out, "cargo xtask explain {id}  # {}", entry.rule)?;
        }
        return listed(out, err);
    };
    if design::is_id(asked) {
        return match designed(asked) {
            Ok(said) => writeln!(out, "{}", said.print(Form::Text)?).map(|()| 0),
            Err(failure) => writeln!(err, "{}", failure.print(Form::Text)).map(|()| UNJUDGED),
        };
    }
    let named = |(id, entry): &&(String, Entry)| id == asked || entry.shows(asked);
    let own = rules.iter().find(named);
    if let Some((id, entry)) = own {
        writeln!(out, "{}", said(id, entry).print(Form::Text)?)?;
    }
    let page = TOOLS
        .iter()
        .find_map(|(prefix, page)| Some(page.replace("{rule}", asked.strip_prefix(prefix)?)));
    if let Some(page) = &page {
        writeln!(out, "{page}")?;
    }
    if own.is_some() || page.is_some() {
        return Ok(0);
    }
    let why = format!("no rule of ours and no tool's is named `{asked}`");
    let fix = "give the rule as a finding names it, such as `clippy/unwrap_used`, or run `cargo xtask explain`, which lists ours";
    writeln!(
        err,
        "{}",
        Failure::new("xtask", &why, fix).print(Form::Text)
    )
    .map(|()| UNJUDGED)
}

/// Returns a rule of ours as a finding of it, at the first file that holds it: with the fault that it refuses, or, for a judged rule, what a model is asked it of, its cases, and, after what it does not see itself, what no judged rule sees.
fn said(id: &str, entry: &Entry) -> Finding {
    let case = &entry.case;
    let (case, common) = if entry.judged.is_empty() {
        (format!("A fault that it refuses: `{case}`."), String::new())
    } else {
        let scopes: Vec<String> = entry.judged.iter().map(Scope::said).collect();
        let scopes = scopes.join("; of ");
        let case = format!(
            "It is for a model to judge, as advice that gates nothing, of {scopes}. Its cases: `{case}`."
        );
        (case, format!(" {}", judged::unseen()))
    };
    let shown = match entry.shown.join("`, `") {
        none if none.is_empty() => none,
        names => format!(" Its findings carry the name of the lint that holds it: `{names}`."),
    };
    let unseen = entry.unseen.as_ref();
    let unseen = unseen.map_or_else(String::new, |what| format!(" It does not see: {what}"));
    let (rule, because) = (entry.rule.trim_end_matches('.'), &entry.because);
    Finding {
        path: entry.held.first().cloned().unwrap_or_default(),
        line: 1,
        rule: id.to_owned(),
        message: format!(
            "{}{shown} {case}{unseen}{common}",
            sentence(&format!("{rule}, {because}"))
        ),
        fix: sentence(&entry.fix),
    }
}

/// The design rules that the index lists, with the root that it was read from, or why there are none.
type Designs = Result<(Vec<design::Rule>, PathBuf), String>;

/// Returns the design rules of the checkout, or the failure of an index that cannot be read.
fn designs() -> Result<Designs, Failure> {
    match members::root() {
        Ok(root) => Ok(design::rules(&root)?.map(|rules| (rules, root))),
        Err(why) => Ok(Err(why)),
    }
}

/// Lists the design rules after ours, each as the command that explains it, or says on `err` why there are none to list. Returns the exit: 0, or 2 where their index cannot be read.
fn listed(out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let designs = match designs() {
        Ok(designs) => designs,
        Err(failure) => return writeln!(err, "{}", failure.print(Form::Text)).map(|()| UNJUDGED),
    };
    match designs {
        Ok((rules, _)) => {
            for rule in rules {
                let (id, what) = (&rule.id, sentence(&rule.what));
                writeln!(out, "cargo xtask explain {id}  # {what}")?;
            }
        }
        Err(why) => writeln!(
            err,
            "note: no design rule is listed: {why}; {}",
            design::FIX
        )?,
    }
    Ok(0)
}

/// Returns the design rule `asked` from the index as a finding of it, or the failure of a checkout that holds no index, of an index that lists no such rule, or of a file of the two that cannot be read.
fn designed(asked: &str) -> Result<Finding, Failure> {
    let (rules, root) = designs()?.map_err(|why| Failure::new("xtask", &why, design::FIX))?;
    let Some(rule) = rules.iter().find(|rule| rule.id == asked) else {
        return Err(Failure::new(
            "xtask",
            &format!("`{INDEX}` lists no design rule `{asked}`"),
            "give a design rule by the id that its leaf gives it, or run `cargo xtask explain`, which lists them",
        ));
    };
    design_said(&root, rule)
}

/// Returns a design rule as a finding of it, at the line of its heading in its leaf: what holds, and what holds it, which may be a reader alone. A leaf that is not there has no line, so the rule is said at the first.
fn design_said(root: &Path, rule: &design::Rule) -> Result<Finding, Failure> {
    let leaf = tree::text(root, &rule.leaf)?.unwrap_or_default();
    // The rule's own heading, `### <id>` outside a fence of code, as the generator reads a leaf; the first line that names it only where no heading does, since another rule's heading, a paragraph or a fence may cite it above.
    let heading = |line: &str| {
        let after = line
            .strip_prefix("### ")
            .and_then(|rest| rest.strip_prefix(rule.id.as_str()));
        after.is_some_and(|after| after.is_empty() || after.starts_with(' '))
    };
    let fenced = fenced(&leaf);
    let own = leaf
        .lines()
        .zip(&fenced)
        .position(|(line, &fenced)| !fenced && heading(line));
    let line = own.or_else(|| leaf.lines().position(|line| line.contains(&rule.id)));
    let what = rule.what.trim_end_matches('.');
    Ok(Finding {
        path: rule.leaf.clone(),
        line: line.map_or(1, |above| u32::try_from(above + 1).unwrap_or(u32::MAX)),
        rule: rule.id.clone(),
        message: sentence(&format!("{what}. It is held by {}", rule.held)),
        fix: sentence(
            "do as its leaf says, which says why; a design rule is changed in its leaf, and `pnpm --dir ui run gen` writes the index from it",
        ),
    })
}

/// Returns, for each line of a leaf, whether it stands in a fence of code, its opening and closing lines with it, as the design system's generator reads one: a fence opens at up to three spaces and three backticks or tildes or more, closes at a line of its own character alone at least as long, and one that never closes runs to the end.
fn fenced(leaf: &str) -> Vec<bool> {
    let mark = |line: &str| {
        let indent = line.chars().take_while(|&c| c == ' ').count();
        let text = line.trim_start_matches(' ');
        let first = text
            .chars()
            .next()
            .filter(|first| matches!(first, '`' | '~'))?;
        let run = text.chars().take_while(|&c| c == first).count();
        (indent <= 3 && run >= 3).then_some((first, run))
    };
    let mut open: Option<(char, usize)> = None;
    leaf.lines()
        .map(|line| {
            let here = mark(line);
            match (open, here) {
                (None, _) => {
                    open = here;
                    here.is_some()
                }
                (Some((first, run)), Some((closing, length)))
                    if closing == first
                        && length >= run
                        && line.trim().chars().all(|c| c == first) =>
                {
                    open = None;
                    true
                }
                (Some(_), _) => true,
            }
        })
        .collect()
}
