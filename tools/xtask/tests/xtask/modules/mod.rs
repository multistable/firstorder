// SPDX-License-Identifier: Apache-2.0
//! The checks of the member `terraform`, as `verify` runs them, with the pinned Terraform and tflint, and the repository's own `members.toml` and settings of tflint, over modules that each test plants one fault in.
//!
//! `module/` is a module that every check takes: it says a greeting by Terraform's own provider alone, and its one test plans it.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::tree::Tree;

mod calls;
mod reading;
mod sealed;

/// The repository's root.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The module's folder in a test's repository.
const MODULE: &str = "terraform/greeter";

/// A Terraform provider that the planted modules require beside Terraform's own, which no check installs: the checks that would install it pass the module over.
const NULL: &str = "terraform {\n  required_providers {\n    null = {\n      source  = \"hashicorp/null\"\n      version = \"BOUND\"\n    }\n  }\n}\n\nresource \"null_resource\" \"held\" {}\n";

/// A lock of the provider of [`NULL`], with a version and, in the place of `HASHES`, its hashes or none. The hashes are a test's own, of no package.
const LOCK: &str = "# This file is maintained automatically by \"terraform init\".\n\nprovider \"registry.terraform.io/hashicorp/null\" {\n  version     = \"3.2.3\"\n  constraints = \">= 3.0.0\"\n  hashes = [\nHASHES  ]\n}\n";

/// Returns a repository of the test `name`, a checkout of git, with the repository's own members and settings of tflint, and with no module. The member `terraform` has each of its checks but `cases`, which runs these tests.
fn bare(name: &str) -> Tree {
    let members = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let (above, cases) = members
        .split_once("[member.terraform.check.cases]\n")
        .unwrap();
    let (_, below) = cases.split_once("\n\n").unwrap();
    let tree = Tree::new(name, &format!("{above}{below}"));
    tree.run("git init --quiet");
    let settings = "tools/xtask/tflint.hcl";
    tree.write(
        settings,
        &fs::read_to_string(format!("{ROOT}/{settings}")).unwrap(),
    );
    tree.write("terraform/AGENTS.md", "The Terraform modules.\n");
    tree
}

/// Returns a repository of the test `name` that holds the module that every check takes, once `plant` has changed it.
fn moduled(name: &str, plant: impl FnOnce(&Tree)) -> Tree {
    let tree = bare(name);
    copied(&tree, "module", MODULE);
    plant(&tree);
    tree
}

/// Copies the file or the folder `from` of this test's folder into the repository, at `to`.
fn copied(tree: &Tree, from: &str, to: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/xtask/modules")
        .join(from);
    if path.is_file() {
        tree.write(to, &fs::read_to_string(path).unwrap());
        return;
    }
    for entry in fs::read_dir(path).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        copied(tree, &format!("{from}/{name}"), &format!("{to}/{name}"));
    }
}

/// Replaces `was` with `now` in the file `name` of the repository, once.
fn changed(tree: &Tree, name: &str, was: &str, now: &str) {
    let text = tree.read(name);
    let changed = text.replacen(was, now, 1);
    assert_ne!(changed, text, "{name}");
    tree.write(name, &changed);
}

/// Gives the module's greeting a value of its own, which its test then expects and gives none in the place of: so a value from anywhere else fails the test.
fn defaulted(tree: &Tree) {
    let described = "  description = \"What the module says.\"\n";
    let valued = format!("{described}  default     = \"hello\"\n");
    let variables = format!("{MODULE}/variables.tf");
    changed(tree, &variables, described, &valued);
    let given = "variables {\n  greeting = \"hello\"\n}\n\n";
    let tests = format!("{MODULE}/tests/plan.tftest.hcl");
    changed(tree, &tests, given, "");
}

/// Returns each file at or below `path` that git does not hold, as it holds none of these repositories' files: those that the test wrote, and those that a check did, by their paths from the root, in order.
fn written(tree: &Tree, path: &str) -> Vec<String> {
    let listed = tree.run(&format!("git ls-files --others {path}"));
    assert_eq!(listed.exit, Some(0), "{}", listed.err);
    listed.out.lines().map(str::to_owned).collect()
}

/// Returns each finding of a run of the member's checks, as `<rule> <path>:<line>: <message>`, in order, once no tool has failed.
fn found(tree: &Tree) -> Vec<String> {
    found_with(tree, &[])
}

/// Returns what [`found`] does, of a run with the variables `with` too.
fn found_with(tree: &Tree, with: &[(&str, &str)]) -> Vec<String> {
    let line = format!(
        "{} verify --member terraform --format json",
        env!("CARGO_BIN_EXE_xtask")
    );
    let said = tree.run_with(&line, with);
    assert!(
        said.err.contains(" and no failed tool in 5 commands"),
        "{}",
        said.err
    );
    let found = said.out.lines().map(|line| {
        let one: Value = serde_json::from_str(line).unwrap();
        let [rule, path, message] =
            ["rule", "path", "message"].map(|key| one[key].as_str().unwrap().to_owned());
        format!("{rule} {path}:{}: {message}", one["line"])
    });
    let mut found: Vec<String> = found.collect();
    found.sort();
    found
}

/// Returns the rule and the place of each finding, as `<rule> <path>:<line>`.
fn placed(found: &[String]) -> Vec<&str> {
    found
        .iter()
        .map(|line| {
            line.split_once(": ")
                .map_or(line.as_str(), |(place, _)| place)
        })
        .collect()
}

/// The member passes with no module, and with a module that every check takes.
///
/// Scenario: the checks run where `terraform/` holds its hub alone; then where it holds the module.
///
/// Expected behavior:
/// - each run exits 0, with no finding and no failed tool in the five checks;
/// - no check writes in the module's folder.
#[test]
fn the_member_passes_with_no_module_and_with_one_that_every_check_takes() {
    let none = bare("modules-none");
    let tree = moduled("modules-one", |_| {});

    let empty = none.xtask("verify --member terraform");
    let found = found(&tree);

    assert_eq!(empty.exit, Some(0), "{}", empty.err);
    assert!(
        empty
            .err
            .contains("no finding and no failed tool in 5 commands"),
        "{}",
        empty.err
    );
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        written(&tree, MODULE),
        [
            "main.tf",
            "outputs.tf",
            "tests/plan.tftest.hcl",
            "variables.tf"
        ]
        .map(|file| format!("{MODULE}/{file}"))
    );
}

/// Nothing of the machine's own settings for Terraform and tflint changes a verdict, and none of them is read.
///
/// Scenario: the module's greeting has a value of its own, which its test expects. The run is given another value for it, words that Terraform refuses, a file of Terraform's settings that does not parse, a folder of what Terraform installs inside the module, a credential of a cloud, and a folder of tflint's plugins that holds a program in the place of tflint's own rules, which fails; and the module holds such a folder too, where tflint looks for one.
///
/// Expected behavior:
/// - the run finds nothing, as it does with none of them;
/// - nothing is written in the module's folder.
#[test]
fn the_machine_s_settings_change_no_verdict() {
    let tree = moduled("modules-sealed", defaulted);
    tree.write("broken.tfrc", "provider_installation {\n");
    let inside = tree.run("pwd").out.trim().to_owned();
    let (settings, data) = (
        format!("{inside}/broken.tfrc"),
        format!("{inside}/{MODULE}/.terraform"),
    );

    let plugins = format!("{inside}/plugins");
    for folder in ["plugins", &format!("{MODULE}/.tflint.d/plugins")] {
        let program = format!("{folder}/tflint-ruleset-terraform");
        tree.write(&program, "#!/bin/sh\nexit 1\n");
        tree.run(&format!("chmod +x {program}"));
    }

    let found = found_with(
        &tree,
        &[
            ("TF_CLI_CONFIG_FILE", &settings),
            ("TF_DATA_DIR", &data),
            ("TF_VAR_greeting", "goodbye"),
            ("TF_CLI_ARGS", "-no-such-word"),
            ("AWS_ACCESS_KEY_ID", "AKIDEXAMPLE"),
            ("TFLINT_PLUGIN_DIR", &plugins),
        ],
    );

    assert_eq!(found, Vec::<String>::new());
    assert!(
        !written(&tree, MODULE)
            .iter()
            .any(|file| file.contains(".terraform"))
    );
}

/// A file that Terraform would lay out otherwise is refused, at the file, and by no other check.
///
/// Scenario: `main.tf` gains a block whose `=` stands two spaces from its key.
///
/// Expected behavior:
/// - the one finding is `layout`'s, at `main.tf`.
#[test]
fn a_file_that_the_formatter_would_change_is_refused() {
    let tree = moduled("modules-layout", |tree| {
        changed(tree, &format!("{MODULE}/main.tf"), "input = ", "input  = ");
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("layout {MODULE}/main.tf:1")],
        "{found:?}"
    );
}

/// A module that does not validate is refused by `terraform validate`, at the line that Terraform names; and its test, which cannot run, by `terraform test`.
///
/// Scenario: the output names a variable that the module does not declare.
///
/// Expected behavior:
/// - the findings are `terraform/validate`'s at the output's value, with Terraform's words, and `terraform/test`'s at the same line.
#[test]
fn a_module_that_does_not_validate_is_refused() {
    let tree = moduled("modules-validate", |tree| {
        changed(
            tree,
            &format!("{MODULE}/outputs.tf"),
            "terraform_data.said.output",
            "var.missing",
        );
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("terraform/test {MODULE}/outputs.tf:5"),
            format!("terraform/validate {MODULE}/outputs.tf:5"),
        ],
        "{found:?}"
    );
    assert!(
        found[1].contains("Reference to undeclared input variable"),
        "{found:?}"
    );
}

/// A module that tflint refuses is refused by the rule of tflint that names it, and by no other check.
///
/// Scenario: the module declares a variable, with a value, that it never reads.
///
/// Expected behavior:
/// - the one finding is `tflint/terraform_unused_declarations`', at the variable.
#[test]
fn a_module_that_the_linter_refuses_is_refused() {
    let tree = moduled("modules-lint", |tree| {
        let unused = "\nvariable \"unread\" {\n  description = \"What the module never reads.\"\n  type        = string\n  default     = \"nothing\"\n}\n";
        let variables = tree.read(&format!("{MODULE}/variables.tf"));
        tree.write(
            &format!("{MODULE}/variables.tf"),
            &format!("{variables}{unused}"),
        );
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!(
            "tflint/terraform_unused_declarations {MODULE}/variables.tf:8"
        )],
        "{found:?}"
    );
}

/// A test of the module that fails is refused by `terraform test`, at its assertion, and by no other check.
///
/// Scenario: the test expects another greeting than the one that its variables give.
///
/// Expected behavior:
/// - the one finding is `terraform/test`'s, at the assertion, naming the run and what it asserts.
#[test]
fn a_test_that_fails_is_refused() {
    let tree = moduled("modules-test", |tree| {
        changed(
            tree,
            &format!("{MODULE}/tests/plan.tftest.hcl"),
            "== \"hello\"",
            "== \"goodbye\"",
        );
    });

    let found = found(&tree);

    assert_eq!(
        found,
        [format!(
            "terraform/test {MODULE}/tests/plan.tftest.hcl:11: The run `says_its_greeting` of `tests/plan.tftest.hcl`: Test assertion failed: The module does not say its greeting."
        )]
    );
}

/// A Terraform provider that a module requires is refused where its lock does not hold it, where its lock gives it no hash, and where it is required with no lower bound; and such a module is neither validated nor tested.
///
/// Scenario: three modules each require a provider beside Terraform's own and use it: one with no lock; one whose lock gives it a version and no hash; and one required at an exact version, whose lock holds it with its hashes.
///
/// Expected behavior:
/// - the findings are TF-001's: at the first one's lock and the second's, and at the third's folder; and no other check's.
#[test]
fn a_provider_that_its_lock_does_not_pin_is_refused() {
    let tree = bare("modules-pinned");
    let hashes = "    \"h1:0000000000000000000000000000000000000000000=\",\n";
    for (name, bound, lock) in [
        ("unlocked", ">= 3.0", None),
        ("unhashed", ">= 3.0", Some("")),
        ("unbound", "3.2.3", Some(hashes)),
    ] {
        let folder = format!("terraform/{name}");
        copied(&tree, "module", &folder);
        let main = tree.read(&format!("{folder}/main.tf"));
        tree.write(
            &format!("{folder}/main.tf"),
            &format!("{main}\n{}", NULL.replace("BOUND", bound)),
        );
        if let Some(hashes) = lock {
            tree.write(
                &format!("{folder}/.terraform.lock.hcl"),
                &LOCK.replace("HASHES", hashes),
            );
        }
    }

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            "TF-001 terraform/unbound:1",
            "TF-001 terraform/unhashed/.terraform.lock.hcl:1",
            "TF-001 terraform/unlocked/.terraform.lock.hcl:1",
        ],
        "{found:?}"
    );
    assert!(
        found[0].contains("with no lower bound, as `>= <version>`, but as `3.2.3`"),
        "{found:?}"
    );
}

/// A module whose Terraform providers cannot be listed is refused once: by TF-001, with Terraform's words, where Terraform can read the module, which is then neither validated nor tested; and by `terraform init` alone where it cannot.
///
/// Scenario: two modules each hold a `backend` block, which Terraform lists nothing of a module with before it is initialised. One requires a Terraform provider at an exact version, with no lock; the other holds a block of a kind that Terraform does not know.
///
/// Expected behavior:
/// - of the first, the one finding is TF-001's, at its folder, and says what Terraform says;
/// - of the second, the findings are `terraform/init`'s, one of them at the block, and none is TF-001's.
#[test]
fn a_module_whose_providers_cannot_be_listed_is_refused_once() {
    let tree = bare("modules-unlistable");
    let backend = "\nterraform {\n  backend \"http\" {\n    address = \"https://registry.invalid/state\"\n  }\n}\n";
    let requires = NULL.replace("BOUND", "3.2.3");
    for (name, more) in [("kept", requires.as_str()), ("unread", "nonsense {}\n")] {
        let folder = format!("terraform/{name}");
        copied(&tree, "module", &folder);
        let main = format!("{folder}/main.tf");
        let text = format!("{}{backend}\n{more}", tree.read(&main));
        tree.write(&main, &text);
    }

    let found = found(&tree);

    let (kept, unread): (Vec<String>, Vec<String>) = found
        .into_iter()
        .partition(|line| line.contains(" terraform/kept"));
    assert_eq!(placed(&kept), ["TF-001 terraform/kept:1"], "{kept:?}");
    assert!(
        kept[0].contains("requires: Backend initialization required"),
        "{kept:?}"
    );
    assert!(
        unread
            .iter()
            .all(|line| line.starts_with("terraform/init ")),
        "{unread:?}"
    );
    assert!(
        placed(&unread).contains(&"terraform/init terraform/unread/main.tf:19"),
        "{unread:?}"
    );
}

/// A module that calls a module outside its own folder is refused, at the call, and is neither validated nor tested.
///
/// Scenario: the module calls a module of a registry, at a version.
///
/// Expected behavior:
/// - the one finding is TF-002's, at the `module` block.
#[test]
fn a_module_that_calls_another_outside_its_folder_is_refused() {
    let tree = moduled("modules-calls", |tree| {
        let call = "\nmodule \"elsewhere\" {\n  source  = \"example/greeting/aws\"\n  version = \"1.0.0\"\n}\n";
        let main = tree.read(&format!("{MODULE}/main.tf"));
        tree.write(&format!("{MODULE}/main.tf"), &format!("{main}{call}"));
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("TF-002 {MODULE}/main.tf:13")],
        "{found:?}"
    );
}

/// A run of a test that applies what it plans is refused, at the run, and by no other check, and no check applies it.
///
/// Scenario: the module would write a file as it is applied; and its run gives up its `command = plan`, so that it applies by default.
///
/// Expected behavior:
/// - the one finding is TF-003's, at the line of the `run`;
/// - the file is not there.
#[test]
fn a_test_that_applies_is_refused() {
    let tree = moduled("modules-applies", |tree| {
        changed(
            tree,
            &format!("{MODULE}/tests/plan.tftest.hcl"),
            "  command = plan\n\n",
            "",
        );
        let main = format!("{MODULE}/main.tf");
        let makes = "\nresource \"terraform_data\" \"made\" {\n  provisioner \"local-exec\" {\n    command = \"touch '{root}/made'\"\n  }\n}\n";
        tree.write(&main, &format!("{}{makes}", tree.read(&main)));
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("TF-003 {MODULE}/tests/plan.tftest.hcl:7")],
        "{found:?}"
    );
    assert_eq!(written(&tree, "made"), Vec::<String>::new());
}

/// A module with no test is refused, at its folder, and by no other check.
///
/// Scenario: the module's one file of tests is taken away.
///
/// Expected behavior:
/// - the one finding is TF-004's, at the module's folder.
#[test]
fn a_module_with_no_test_is_refused() {
    let tree = moduled("modules-untested", |tree| {
        tree.run(&format!("rm -r {MODULE}/tests"));
    });

    let found = found(&tree);

    assert_eq!(placed(&found), [format!("TF-004 {MODULE}:1")], "{found:?}");
}
