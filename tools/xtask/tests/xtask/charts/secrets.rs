// SPDX-License-Identifier: Apache-2.0
//! The secrets that a chart must not carry, planted in its values and in what it renders of them, beside the forms by which it names a Secret of the cluster.

use super::{CHART, charted, found, line_of, placed, stands_in};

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
