// SPDX-License-Identifier: Apache-2.0
//! The secrets that a chart must not carry, planted in its values and in what it renders of them, beside the forms by which it names a Secret of the cluster.

use super::{CHART, charted, found, line_of, stands_in};
use crate::tree::{Tree, placed};

/// Pairs of a file of values that each give a secret as a text: under each name that the rule lists, in more than one case and spelling, and in each form of a pair, of a text and of a variable that it reads.
const GIVEN: [&str; 24] = [
    "password: open",
    "DATABASE_PASSWORD: open",
    "passwd: open",
    "passphrase: open",
    "signingPassphrase: open",
    "token: open",
    "apiKey: open",
    "api_key: open",
    "api-key: open",
    "privateKey: open",
    "secretKey: open",
    "SECRET_KEY: open",
    "accessKey: open",
    "AWS_SECRET_ACCESS_KEY: open",
    "credential: open",
    "credentials: open",
    "clientSecret: open",
    "\"password\": 'open'",
    "password: 451",
    "password: |\n  open",
    "database: {password: open}",
    "env: [{name: A_TOKEN, value: open}]",
    "env: [{'name': 'A_TOKEN', 'value': 'open'}]",
    "tls.token: open",
];

/// Pairs of a file of values that give none: a value that is left empty, is no text, or that an alias gives, and a name that says no secret.
const NAMED: [&str; 14] = [
    "password: \"\"",
    "password: ''",
    "password: null",
    "password: Null",
    "password: ~",
    "password:",
    "password: true",
    "password: false",
    "password: *a",
    "password: {secret: a, key: b}",
    "tokens: []",
    "secret: a",
    "key: a",
    "tokenReview: a",
];

/// The files of a chart that hold a password as a text, and whether the rule reads each.
const FILES: [(&str, bool); 9] = [
    ("values.yaml", true),
    ("values-prod.yaml", true),
    ("values-prod.yml", true),
    ("charts/a/values.yaml", true),
    ("ci/values/a.yaml", true),
    ("ci/rendered/a.yaml", true),
    ("ci/refused/a.yaml", false),
    ("ci/refused/values-a.yaml", false),
    ("templates/a.yaml", false),
];

/// A text under each name that says it is a secret is refused, in each form that the rule reads, and an empty value under such a name is not.
///
/// Scenario: the check of our rules, as `members.toml` runs it for the charts, reads a chart whose `values.yaml` holds the pairs that give a secret, and then those that give none; and a second chart, each of whose files holds a password as a text: its values, two other files of values beside them, a subchart's, those under `ci/values/`, a rendered copy, two files of values that the chart must refuse, and a template.
///
/// Expected behavior:
/// - each pair that gives a secret is one finding, SEC-002's, at its line, which says what `explain SEC-002` says to do, and no pair that gives none is one;
/// - each file of the second chart holds one finding, but the values that it must refuse and the template, which hold none.
#[test]
fn a_text_under_each_name_of_a_secret_is_refused_in_each_file_that_gives_values() {
    let tree = Tree::ruled("charts-names", "charts", "SEC-002");
    let mut refused = Vec::new();
    let mut text = String::new();
    for pair in GIVEN {
        let line = text.lines().count() + 1;
        refused.push(format!("[SEC-002] charts/named/values.yaml:{line}"));
        text = format!("{text}{pair}\n");
    }
    for pair in NAMED {
        text = format!("{text}{pair}\n");
    }
    tree.write("charts/named/values.yaml", &text);
    for (file, read) in FILES {
        let path = format!("charts/filed/{file}");
        tree.write(&path, "password: open\n");
        if read {
            refused.push(format!("[SEC-002] {path}:1"));
        }
    }
    refused.sort();

    let said = tree.xtask("verify");

    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert_eq!(said.placed(), refused, "{}", said.out);
    tree.says_explained(&said.out, "[SEC-002] ", "SEC-002");
}

/// A secret that a chart gives as a text is refused in its own values, in a file of values, in a `ConfigMap` and in a container's variable; the name and the key of a Secret of the cluster are not.
///
/// Scenario: `values.yaml` gives a client's secret as a text, and the other file of values gives another; the `ConfigMap` holds it as a password, and a Pod's container is given a token as a text. Beside them, `values.yaml` names a password by its Secret and its key and sets a token to nothing; the Pod mounts no token of its service account and takes a password by a reference; and a variable of another name is given a text. The Pod's schema stands in the kept ones for the test, so that the secrets are the one fault.
///
/// Expected behavior:
/// - the findings are SEC-002's: one in each file of values, at the client's secret, and two in each rendered copy, at the password and at the token's text; and no other finding.
#[test]
fn a_secret_that_a_chart_gives_as_a_text_is_refused() {
    let digest = "0".repeat(64);
    let tree = charted("charts-given", |tree| {
        stands_in(tree, "pod-v1.json");
        let schema = tree.read(&format!("{CHART}/values.schema.json"));
        let named = r#""clientSecret": { "type": "string" },
    "database": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "password": {
          "type": "object",
          "additionalProperties": false,
          "properties": { "secret": { "type": "string" }, "key": { "type": "string" } }
        },
        "token": { "type": "null" }
      }
    },
    "greeting""#;
        tree.write(
            &format!("{CHART}/values.schema.json"),
            &schema.replacen("\"greeting\"", named, 1),
        );
        tree.write(
            &format!("{CHART}/values.yaml"),
            "greeting:\n  text: hello\nclientSecret: open\ndatabase:\n  password:\n    secret: greeter\n    key: password\n  token: null\n",
        );
        tree.write(
            &format!("{CHART}/ci/values/other.yaml"),
            "clientSecret: \"0451\"\n",
        );
        let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
        tree.write(
            &format!("{CHART}/templates/configmap.yaml"),
            &format!("{template}  password: {{{{ .Values.clientSecret | quote }}}}\n"),
        );
        let pod = format!(
            "apiVersion: v1\nkind: Pod\nmetadata:\n  name: greeter\nspec:\n  automountServiceAccountToken: false\n  containers:\n    - name: greeter\n      image: registry.example/greeter@sha256:{digest}\n      env:\n        - name: GREETER_PASSWORD\n          valueFrom:\n            secretKeyRef:\n              name: {{{{ .Values.database.password.secret }}}}\n              key: {{{{ .Values.database.password.key }}}}\n        - name: GREETER_WORD\n          value: spoken\n        - name: GREETER_TOKEN\n          value: open\n"
        );
        tree.write(&format!("{CHART}/templates/pod.yaml"), &pod);
    });

    let found = found(&tree);

    let mut expected = vec![
        format!("SEC-002 {CHART}/ci/values/other.yaml:1"),
        format!("SEC-002 {CHART}/values.yaml:3"),
    ];
    for name in ["other.yaml", "values.yaml"] {
        for opening in ["password: ", "value: open"] {
            let line = line_of(&tree, name, opening);
            expected.push(format!("SEC-002 {CHART}/ci/rendered/{name}:{line}"));
        }
    }
    expected.sort();
    assert_eq!(placed(&found), expected, "{found:?}");
}
