// SPDX-License-Identifier: Apache-2.0
//! What Terraform reaches as the checks run it, where the rules of ours have not judged the module first.

use std::fs;
use std::path::Path;

use super::{Module, Over, Sealed, TERRAFORM};
use crate::tool::Scratch;

/// An address that a module names is not asked for, where nothing refused the module first: Terraform is told of a proxy that leads nowhere, and stops there.
///
/// Scenario: Terraform, as the checks run it, is told to fetch what two modules call: one an archive, and the other a module of a registry, each at a name that nothing answers.
///
/// Expected behavior:
/// - Terraform fails at each, and says that the proxy of port 0 did not take it, and not that it looked for the name.
#[test]
fn a_source_that_the_rules_missed_is_not_asked_for() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let sealed = Sealed {
        own: Scratch::new(root, "nowhere").unwrap(),
        path: std::env::var_os("PATH").unwrap(),
    };
    for (name, source) in [
        ("archive", "https://registry.invalid/far.zip"),
        ("registry", "registry.invalid/a/b/c"),
    ] {
        let module = Module {
            folder: format!("{TERRAFORM}/{name}"),
            code: Vec::new(),
            tests: Vec::new(),
        };
        let folder = sealed.own.path().join(Over::Whole.folder());
        let folder = folder.join(&module.folder);
        fs::create_dir_all(&folder).unwrap();
        let call = format!("module \"far\" {{\n  source = \"{source}\"\n}}\n");
        fs::write(folder.join("main.tf"), call).unwrap();

        let ended = sealed.terraform(Over::Whole, &module, &["get", "-no-color"]);

        let ended = ended.unwrap();
        let said = String::from_utf8(ended.stderr).unwrap();
        let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(!ended.status.success(), "{said}");
        let proxy = "proxyconnect tcp: dial tcp 127.0.0.1:0: ";
        assert!(said.contains(proxy), "{said}");
    }
}
