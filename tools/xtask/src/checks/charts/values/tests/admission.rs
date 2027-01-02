// SPDX-License-Identifier: Apache-2.0
//! What the chart of a pool says twice of its rules of admission: each refusal's sentence, which a trial on a cluster expects as the rule gives it, and the form of an attempt's name, which the rule, the schema of values, the chart's page and the program each write. A test of the runner holds the Job that it makes to the rule itself, and to the schema of a Job at each version of Kubernetes whose schemas are kept, which is held here to be each of them.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::numbers;

/// The folder of a trial's files.
const TRIAL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../charts/firstorder-pool/ci/admission"
);

/// What the chart renders with the values that a trial installs it with: its three rules of admission as a cluster is given them, which CHART-004 holds to their templates.
const RENDERED: &str =
    include_str!("../../../../../../../charts/firstorder-pool/ci/rendered/example.yaml");

/// What the line of a trial's file opens with that says what the cluster is to answer.
const SAYS: &str = "# The cluster says: ";

/// Returns each message of the chart's rules of admission.
fn messages() -> Vec<String> {
    let rendered: Vec<Value> = serde_saphyr::from_multiple(RENDERED).unwrap();
    rendered
        .iter()
        .filter(|manifest| manifest["kind"] == "ValidatingAdmissionPolicy")
        .flat_map(|rule| rule["spec"]["validations"].as_array().unwrap())
        .map(|asked| asked["message"].as_str().unwrap().to_owned())
        .collect()
}

/// Returns each file of `folder`, by its name, with the sentences that it says a cluster answers.
fn sentences(folder: &Path) -> Vec<(String, Vec<String>)> {
    let files = fs::read_dir(folder).unwrap().map(|file| file.unwrap());
    files
        .filter(|file| file.file_type().unwrap().is_file())
        .map(|file| {
            let text = fs::read_to_string(file.path()).unwrap();
            let says = text.lines().filter_map(|line| line.strip_prefix(SAYS));
            (
                file.file_name().into_string().unwrap(),
                says.map(str::to_owned).collect(),
            )
        })
        .collect()
}

/// Each file of a trial that a cluster is to refuse says what the cluster answers, in the words of one message of the chart's rules, and each message has such a file: so whoever changes a message, or adds a rule, changes the trial that shows it.
///
/// Scenario: the files of `ci/admission/` and of `ci/admission/refused/`, and the messages of the three rules of admission of the chart `firstorder-pool`; each read as the repository keeps it.
///
/// Expected behavior:
/// - the Job that is let in says nothing, and each other file says one sentence, which is how exactly one message begins;
/// - each message begins as the sentence of a file says, but the one that refuses whoever is not the pool's runner, which the trial shows by making the Job as somebody else.
#[test]
fn each_refusal_that_a_trial_expects_is_a_message_of_the_rule() {
    let messages = messages();
    let trial = Path::new(TRIAL);
    let mut files = sentences(trial);
    files.extend(sentences(&trial.join("refused")));

    let mut shown = Vec::new();
    for (file, said) in &files {
        if file == "job.yaml" {
            assert_eq!(said, &Vec::<String>::new(), "{file}");
            continue;
        }
        let [said] = said.as_slice() else {
            panic!("`{file}` says {} sentences, and not one", said.len());
        };
        let meant: Vec<_> = messages
            .iter()
            .filter(|message| message.starts_with(said))
            .collect();
        assert_eq!(meant.len(), 1, "`{file}`: {said}");
        shown.extend(meant);
    }

    let unshown: Vec<_> = messages
        .iter()
        .filter(|message| !shown.contains(message))
        .collect();
    assert_eq!(unshown.len(), 1, "{unshown:?}");
    assert!(
        unshown[0].starts_with("The Job is not made by the pool's runner"),
        "{unshown:?}"
    );
}

/// An attempt's name has one form, in the program that gives it, in the rule that asks for it, in the schema that lets no Secret of a kind have it, and on the chart's page.
///
/// Scenario: the source of the runner that names an attempt's Job, and the template of the rule for a Job, the schema of values and the page of the chart `firstorder-pool`; each read as the repository keeps it.
///
/// Expected behavior:
/// - the program declares what a name begins with, and how many hexadecimal digits follow, and the test says that it does not where either is not found;
/// - the rule asks for that form, once, and its message says it; the schema refuses it, and says it; and the page says it, with its length.
#[test]
fn an_attempts_name_has_the_form_that_the_rule_asks_for() {
    let program = include_str!("../../../../../../../crates/cli/runner/src/cluster/job.rs");
    let rule =
        include_str!("../../../../../../../charts/firstorder-pool/templates/admission-jobs.yaml");
    let schema = include_str!("../../../../../../../charts/firstorder-pool/values.schema.json");
    let page = include_str!("../../../../../../../charts/firstorder-pool/README.md");

    let digits = numbers(program, "const HEX: usize = ");
    let digits: usize = digits
        .first()
        .and_then(|digits| digits.parse().ok())
        .expect("`job.rs` declares no `const HEX: usize = <digits>;`");
    let (_, after) = program
        .split_once("const PREFIX: &str = \"")
        .expect("`job.rs` declares no `const PREFIX: &str = \"<prefix>\";`");
    let (prefix, _) = after.split_once('"').unwrap();

    let form = format!("^{prefix}[0-9a-f]{{{digits}}}$");
    let said = format!("`{prefix}` and {digits} hexadecimal digits");
    let length = format!("{} characters in all", prefix.len() + digits);
    assert_eq!(rule.matches(&form).count(), 1, "{form}");
    assert_eq!(rule.matches(&said).count(), 1, "{said}");
    let refused = format!("\"not\": {{ \"pattern\": \"{form}\" }}");
    assert_eq!(schema.matches(&refused).count(), 1, "{refused}");
    assert_eq!(schema.matches(&said).count(), 1, "{said}");
    assert!(page.contains(&said), "{said}");
    assert!(page.contains(&length), "{length}");
}

/// The test of the runner that holds its Job to the schema of a Job takes that schema at each version of Kubernetes whose schemas the repository keeps, so that a version that is added, or taken away, is asked there too.
///
/// Scenario: the folders under `tools/xtask/kubernetes`, and the source of that test, `admitted.rs`, each as the repository keeps it.
///
/// Expected behavior:
/// - the versions whose schema of a Job the source names are those that have a folder, and there is one at least.
#[test]
fn the_runners_job_is_held_to_each_version_whose_schemas_are_kept() {
    let source =
        include_str!("../../../../../../../crates/cli/runner/tests/runner/cluster/admitted.rs");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/kubernetes");
    let kept: BTreeSet<String> = fs::read_dir(folder)
        .unwrap()
        .map(|version| version.unwrap().file_name().into_string().unwrap())
        .collect();

    let after = source.split("tools/xtask/kubernetes/").skip(1);
    let named = after.filter_map(|after| after.split_once("/job-batch-v1.json\""));
    let named: BTreeSet<String> = named.map(|(version, _)| version.to_owned()).collect();

    assert!(!kept.is_empty());
    assert_eq!(named, kept);
}
