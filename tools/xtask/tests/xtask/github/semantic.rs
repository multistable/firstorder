// SPDX-License-Identifier: Apache-2.0
//! What holds the repository's one secret to the one step that asks a model: the whole of `semantic.yml`, held to a copy, and the word `secrets`, counted over the files of `.github/`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

mod steps;

/// The workflow that holds the key, from the root.
const WORKFLOW: &str = ".github/workflows/semantic.yml";

/// The copy that the workflow is held to, below its opening comment.
const COPY: &str = include_str!("semantic.yml");

/// The one place where the word `secrets` stands: the key, in the environment of the step that asks the model.
const KEY: &str = ".jobs.ask.steps.Ask the model, with the key.env.PERCH_API_KEY";

/// Returns a text of YAML below the comment that opens it.
fn below_its_comment(text: &str) -> &str {
    text.split_once("\n\n").map_or(text, |(_, below)| below)
}

/// Returns the parts of a value, each by the name that a reader knows it by: a map's by their keys; and a list's by the name of a step, by the action that a step with none uses, or by the text that an entry is.
fn named(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(map) => map.iter().map(|(key, part)| (key.clone(), part)).collect(),
        Value::Array(list) => {
            let name = |part: &Value| {
                let own = part.get("name").or_else(|| part.get("uses"));
                own.unwrap_or(part)
                    .as_str()
                    .map_or_else(|| part.to_string(), str::to_owned)
            };
            list.iter().map(|part| (name(part), part)).collect()
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    }
}

/// Adds to `faults` each part at `place` in which `found` is not what is `held`, by its place.
fn differ(place: &str, held: &Value, found: &Value, faults: &mut Vec<String>) {
    let [ours, theirs] = [held, found].map(named);
    if held == found {
        return;
    }
    let one_kind = held.is_object() == found.is_object() && held.is_array() == found.is_array();
    if !one_kind || (ours.is_empty() && theirs.is_empty()) {
        faults.push(format!("`{place}` is changed"));
        return;
    }
    let before = faults.len();
    for (name, held) in &ours {
        let place = format!("{place}.{name}");
        match theirs.iter().find(|(other, _)| other == name) {
            Some((_, found)) => differ(&place, held, found, faults),
            None => faults.push(format!("`{place}` is taken out")),
        }
    }
    for (name, _) in &theirs {
        if !ours.iter().any(|(other, _)| other == name) {
            faults.push(format!("`{place}.{name}` is added"));
        }
    }
    if faults.len() == before {
        faults.push(format!(
            "`{place}` holds its parts in another order or number"
        ));
    }
}

/// Returns the place of each bare word `secrets`, in any case of letters, in the keys and the values of what stands at `place`: so a comment is not read, and `secrets: inherit`, which holds no expression, is.
fn secrets_in(place: &str, value: &Value) -> Vec<String> {
    let count = |text: &str| {
        let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
        words
            .filter(|word| word.eq_ignore_ascii_case("secrets"))
            .count()
    };
    let mut places = vec![place.to_owned(); value.as_str().map_or(0, count)];
    for (name, part) in named(value) {
        let below = format!("{place}.{name}");
        if value.is_object() {
            places.extend(vec![below.clone(); count(&name)]);
        }
        places.extend(secrets_in(&below, part));
    }
    places
}

/// Returns what is wrong with who holds the key, each as a sentence, in the files of `.github/`, given by their paths with their texts.
fn faults_of_the_key(files: &BTreeMap<String, String>) -> Vec<String> {
    let mut faults = Vec::new();
    let mut read = BTreeMap::new();
    for (path, text) in files {
        match serde_saphyr::from_str::<Value>(text) {
            Ok(value) => drop(read.insert(path.as_str(), value)),
            Err(error) => faults.push(format!("{path} does not read as YAML: {error}")),
        }
    }
    let held: Value = serde_saphyr::from_str(COPY).unwrap();
    match read.get(WORKFLOW) {
        None => faults.push(format!("{WORKFLOW} is not there")),
        Some(found) => {
            differ("", &held, found, &mut faults);
            let [ours, theirs] = [COPY, &files[WORKFLOW]].map(below_its_comment);
            if faults.is_empty() && ours != theirs {
                faults.push(format!(
                    "{WORKFLOW} differs from its copy in a comment or in its layout"
                ));
            }
        }
    }
    for (path, value) in &read {
        let mut places = secrets_in("", value);
        if let Some(own) = places.iter().position(|place| place == KEY)
            && *path == WORKFLOW
        {
            places.remove(own);
        }
        let more = places.into_iter();
        faults.extend(more.map(|place| format!("{path} holds the word `secrets` at `{place}`")));
    }
    faults
}

/// Returns each file of YAML of this repository's `.github/`, by its path from the root, with its text.
fn of_the_repository() -> BTreeMap<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut folders = vec![root.join(".github")];
    let mut files = BTreeMap::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let yaml = path
                .extension()
                .is_some_and(|end| end == "yml" || end == "yaml");
            if path.is_dir() {
                folders.push(path);
            } else if yaml {
                let name = path.strip_prefix(&root).unwrap().to_str().unwrap();
                files.insert(name.to_owned(), fs::read_to_string(&path).unwrap());
            }
        }
    }
    files
}

/// The one secret of the repository's workflows reaches the one step that asks a model, and the workflow of that step is the one that was read.
///
/// Scenario: each file of YAML under this repository's `.github/`, beside the copy of `semantic.yml`.
///
/// Expected behavior:
/// - there is no fault: `semantic.yml` is its copy, below its opening comment, and the word `secrets` stands in no key and no value of any file but at the key of that step.
#[test]
fn the_key_reaches_one_step_alone() {
    let files = of_the_repository();

    assert!(files.len() > 1, "{:?}", files.keys());
    assert_eq!(faults_of_the_key(&files), Vec::<String>::new());
}

/// The changes to `semantic.yml` of `a_change_to_who_holds_the_key_is_found`: a text of the workflow, what stands in its place, and the fault that each gives.
const CHANGES: [(&str, &str, &str); 23] = [
    (
        "      - name: Install the base's perch\n",
        "      - run: cargo build\n      - name: Install the base's perch\n",
        "`.jobs.ask.steps.{\"run\":\"cargo build\"}` is added",
    ),
    (
        "      - name: Install the base's perch\n",
        "      - name: Install the change's perch\n",
        "`.jobs.ask.steps.Install the base's perch` is taken out|`.jobs.ask.steps.Install the change's perch` is added",
    ),
    (
        "          CASES: ",
        "          MORE: a\n          CASES: ",
        "`.jobs.ask.steps.Ask the model, with the key.env.MORE` is added",
    ),
    (
        "    timeout-minutes: 30\n",
        "    timeout-minutes: 30\n    env:\n      MORE: a\n",
        "`.jobs.ask.env` is added",
    ),
    (
        "  NO_COLOR: \"1\"\n",
        "  NO_COLOR: \"1\"\n  MORE: a\n",
        "`.env.MORE` is added",
    ),
    ("on:\n", "on:\n  push:\n", "`.on.push` is added"),
    (
        "on:\n  pull_request:\n",
        "on:\n  pull_request_target:\n",
        "`.on.pull_request` is taken out|`.on.pull_request_target` is added",
    ),
    (
        "synchronize, reopened]",
        "synchronize, reopened, edited]",
        "`.on.pull_request.types.edited` is added",
    ),
    (
        "    branches: [main]\n",
        "",
        "`.on.pull_request.branches` is taken out",
    ),
    (
        "\npermissions: {}\n",
        "\npermissions: {contents: read}\n",
        "`.permissions.contents` is added",
    ),
    (
        "      contents: read\n",
        "      contents: read\n      id-token: write\n",
        "`.jobs.ask.permissions.id-token` is added",
    ),
    (
        "      contents: read\n",
        "      contents: write\n",
        "`.jobs.ask.permissions.contents` is changed",
    ),
    (
        " && github.event.pull_request.user.login != 'dependabot[bot]'",
        "",
        "`.jobs.ask.if` is changed",
    ),
    (
        "    timeout-minutes: 30\n",
        "    timeout-minutes: 300\n",
        "`.jobs.ask.timeout-minutes` is changed",
    ),
    (
        "        timeout-minutes: 15\n",
        "",
        "`.jobs.ask.steps.Ask the model, with the key.timeout-minutes` is taken out",
    ),
    (
        "https://api.typesafe.ai/",
        "https://api.example.com/",
        "`.jobs.ask.steps.Ask the model, with the key.env.PERCH_BASE_URL` is changed",
    ),
    (
        "PERCH_CONTEXT_LENGTH: \"40000\"",
        "PERCH_CONTEXT_LENGTH: \"30000\"",
        "`.jobs.ask.steps.Ask the model, with the key.env.PERCH_CONTEXT_LENGTH` is changed",
    ),
    (
        "          if [ -z \"$PERCH_API_KEY\" ]; then\n",
        "          if false; then\n",
        "`.jobs.ask.steps.Ask the model, with the key.run` is changed",
    ),
    (
        " --ignore-scripts\n",
        "\n",
        "`.jobs.ask.steps.Install the base's perch.run` is changed",
    ),
    (
        "persist-credentials: false",
        "persist-credentials: true",
        "`.jobs.ask.steps.actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1.with.persist-credentials` is changed",
    ),
    (
        "        run: |\n          token=",
        "        env:\n          KEY: ${{ secrets.PERCH_API_KEY }}\n        run: |\n          token=",
        "`.jobs.ask.steps.Print what was said, as text and never as commands.env` is added|.github/workflows/semantic.yml holds the word `secrets` at `.jobs.ask.steps.Print what was said, as text and never as commands.env.KEY`",
    ),
    (
        "types: [opened, synchronize, ",
        "types: [synchronize, opened, ",
        "`.on.pull_request.types` holds its parts in another order or number",
    ),
    (
        "    # So that the base, ",
        "    # The base, ",
        ".github/workflows/semantic.yml differs from its copy in a comment or in its layout",
    ),
];

/// The steps of a second workflow that takes a secret, each in a way that GitHub reads, with the place of the word: a job's key, or its one step's environment.
const TAKEN: [(&str, &str); 6] = [
    (
        "    uses: ./.github/workflows/b.yml\n    secrets: inherit\n",
        ".jobs.a.secrets",
    ),
    (
        "    env:\n      A: ${{ secrets.PERCH_API_KEY }}\n",
        ".jobs.a.env.A",
    ),
    (
        "    env:\n      A: ${{ toJSON(secrets) }}\n",
        ".jobs.a.env.A",
    ),
    ("    env:\n      A: ${{ secrets['X'] }}\n", ".jobs.a.env.A"),
    ("    env:\n      A: ${{ SECRETS.X }}\n", ".jobs.a.env.A"),
    (
        "    env:\n      A: \"${{ s\\x65crets.X }}\"\n",
        ".jobs.a.env.A",
    ),
];

/// Each way to widen who holds the key is found, by the name of the part that changed, and found alone.
///
/// Scenario: the copy of `semantic.yml` alone, which has no fault, and beside a workflow that names `secrets` in a comment, `no_secrets` in a value and nothing more; then `semantic.yml` with one change at a time, each of `CHANGES`; then a second workflow that takes a secret in one way at a time, each of `TAKEN`; then one that does not read, and no `semantic.yml`.
///
/// Expected behavior:
/// - the first two have no fault;
/// - each change is found by the place of its part, and a step that is renamed as one taken out and one added;
/// - each secret of the second workflow is found by its file and its place, whatever the case of its letters, by an escape too, and where no expression names it;
/// - a file that does not read is a fault, and so is the workflow's absence.
#[test]
fn a_change_to_who_holds_the_key_is_found() {
    let found = |own: &str, other: &str| {
        let files = [(WORKFLOW, own), (".github/workflows/b.yml", other)];
        faults_of_the_key(
            &files
                .map(|(path, text)| (path.to_owned(), text.to_owned()))
                .into(),
        )
    };
    let other = "# secrets\njobs:\n  a:\n    name: no_secrets\n";

    assert_eq!(found(COPY, "{}\n"), Vec::<String>::new());
    assert_eq!(found(COPY, other), Vec::<String>::new());
    for (from, to, says) in CHANGES {
        let changed = COPY.replacen(from, to, 1);
        assert_ne!(changed, COPY, "{from}");
        let says: Vec<&str> = says.split('|').collect();
        assert_eq!(found(&changed, other), says, "{from}");
    }
    for (taken, place) in TAKEN {
        let says = format!(".github/workflows/b.yml holds the word `secrets` at `{place}`");
        assert_eq!(found(COPY, &format!("{other}{taken}")), [says], "{taken}");
    }
    let unread = found(COPY, "jobs: [\n");
    let opens = ".github/workflows/b.yml does not read as YAML: ";
    assert!(
        unread.len() == 1 && unread[0].starts_with(opens),
        "{unread:?}"
    );
    let absent = faults_of_the_key(&BTreeMap::new());
    assert_eq!(absent, [format!("{WORKFLOW} is not there")]);
}
