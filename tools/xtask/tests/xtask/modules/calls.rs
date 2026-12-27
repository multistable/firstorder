// SPDX-License-Identifier: Apache-2.0
//! What a module may call: a module in a folder of its own, which is held to the same rule, and so is what a `run` of its tests calls. Each address here is one that nothing answers.

use super::{MODULE, copied, found, moduled, placed};
use crate::tree::Tree;

/// Adds `text` to the end of the file `name`.
fn added(tree: &Tree, name: &str, text: &str) {
    tree.write(name, &format!("{}{text}", tree.read(name)));
}

/// A module that calls one in its own folder is taken where the rules take both; and where the called one calls outside, that call is refused, and the caller is neither validated nor tested, so that no check asks for what is outside.
///
/// Scenario: the module calls `./parts/inner`, a module that every check takes; then the inner one calls a module from an address that nothing answers.
///
/// Expected behavior:
/// - at first no check finds anything;
/// - then the one finding is TF-002's, at the inner module's call, and no check says that it could not fetch it.
#[test]
fn a_call_of_a_module_that_calls_outside_is_passed_over() {
    let inner = format!("{MODULE}/parts/inner");
    let tree = moduled("modules-inner", |tree| {
        copied(tree, "module", &inner);
        let call =
            "\nmodule \"inner\" {\n  source   = \"./parts/inner\"\n  greeting = var.greeting\n}\n";
        added(tree, &format!("{MODULE}/main.tf"), call);
    });

    let within = found(&tree);
    let call = "\nmodule \"far\" {\n  source = \"https://registry.invalid/far.zip\"\n}\n";
    added(&tree, &format!("{inner}/main.tf"), call);
    let outside = found(&tree);

    assert_eq!(within, Vec::<String>::new());
    assert_eq!(
        placed(&outside),
        [format!("TF-002 {inner}/main.tf:13")],
        "{outside:?}"
    );
}

/// A call whose source ends in a `/` is taken as Terraform takes it: as the same call without it.
///
/// Scenario: the module calls `./parts/inner/`, a module that every check takes.
///
/// Expected behavior:
/// - no check finds anything.
#[test]
fn a_source_that_ends_in_a_slash_is_taken() {
    let tree = moduled("modules-slash", |tree| {
        copied(tree, "module", &format!("{MODULE}/parts/inner"));
        let call =
            "\nmodule \"inner\" {\n  source   = \"./parts/inner/\"\n  greeting = var.greeting\n}\n";
        added(tree, &format!("{MODULE}/main.tf"), call);
    });

    let found = found(&tree);

    assert_eq!(found, Vec::<String>::new());
}

/// The module that a `run` of a test calls is held as any other that the module calls.
///
/// Scenario: three runs that plan each call a module: one of a registry that nothing answers, at a version; one in the folder of another module; and one in a folder of the module's own that holds a module.
///
/// Expected behavior:
/// - the findings are TF-002's, at the `module` blocks of the first two runs, and no other check's.
#[test]
fn a_run_that_calls_a_module_outside_is_refused() {
    let tests = format!("{MODULE}/tests/plan.tftest.hcl");
    let tree = moduled("modules-run-calls", |tree| {
        copied(tree, "module", "terraform/other");
        copied(tree, "module", &format!("{MODULE}/tests/own"));
        for (name, source) in [
            (
                "asks",
                "source  = \"registry.invalid/a/b/c\"\n    version = \"1.0.0\"",
            ),
            ("climbs", "source = \"../other\""),
            ("stays", "source = \"./tests/own\""),
        ] {
            let run = format!(
                "\nrun \"{name}\" {{\n  command = plan\n\n  module {{\n    {source}\n  }}\n}}\n"
            );
            added(tree, &tests, &run);
        }
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("TF-002 {tests}:19"), format!("TF-002 {tests}:28")],
        "{found:?}"
    );
}

/// A call of a folder that holds no module that git lists, or by a value that is no text, is refused at the call.
///
/// Scenario: the module calls a folder that git ignores, whose module calls an address that nothing answers; a folder that is not there; and one that a variable names.
///
/// Expected behavior:
/// - the findings are TF-002's, at each of the three calls, and tflint's, at the two whose folder is not there for it to read; and no other check's.
#[test]
fn a_call_that_names_no_listed_module_is_refused() {
    let tree = moduled("modules-unlisted", |tree| {
        tree.write(".gitignore", "own/\n");
        let call = "module \"far\" {\n  source = \"https://registry.invalid/far.zip\"\n}\n";
        tree.write(&format!("{MODULE}/own/main.tf"), call);
        let calls = "\nmodule \"own\" {\n  source = \"./own\"\n}\n\nmodule \"gone\" {\n  source = \"./gone\"\n}\n\nmodule \"named\" {\n  source = var.greeting\n}\n";
        added(tree, &format!("{MODULE}/main.tf"), calls);
    });

    let found = found(&tree);

    let at = |rule, line| format!("{rule} {MODULE}/main.tf:{line}");
    assert_eq!(
        placed(&found),
        [
            at("TF-002", 13),
            at("TF-002", 17),
            at("TF-002", 21),
            at("tflint", 13),
            at("tflint", 17),
        ],
        "{found:?}"
    );
}

/// A module that reads a state which is kept elsewhere is refused, at the data, and is neither validated nor tested, so that no plan asks for the state.
///
/// Scenario: an output of the module says what it reads from a state at an address that nothing answers, and a `check` block reads another.
///
/// Expected behavior:
/// - the findings are TF-006's, at each block of data, and no other check's.
#[test]
fn a_module_that_reads_a_remote_state_is_refused() {
    let data = |name: &str| {
        format!(
            "data \"terraform_remote_state\" \"{name}\" {{\n  backend = \"http\"\n  config = {{\n    address = \"https://registry.invalid/state\"\n  }}\n}}\n"
        )
    };
    let tree = moduled("modules-state", |tree| {
        let within = data("near").replace('\n', "\n  ");
        let checks = format!(
            "\n{}\ncheck \"reads\" {{\n  {}\n  assert {{\n    condition     = data.terraform_remote_state.near.outputs != null\n    error_message = \"The state holds nothing.\"\n  }}\n}}\n",
            data("far"),
            within.trim_end_matches(' ')
        );
        added(tree, &format!("{MODULE}/main.tf"), &checks);
        let output = "\noutput \"far\" {\n  description = \"What the state holds.\"\n  value       = data.terraform_remote_state.far.outputs\n}\n";
        added(tree, &format!("{MODULE}/outputs.tf"), output);
    });

    let found = found(&tree);

    let at = |line| format!("TF-006 {MODULE}/main.tf:{line}");
    assert_eq!(placed(&found), [at(13), at(21)], "{found:?}");
}
