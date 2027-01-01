// SPDX-License-Identifier: Apache-2.0
//! The Job and the Secret that the launcher makes, held to what the chart of a pool lets in: the rule of admission is read from the chart's rendered copy and judged here, expression by expression, as a cluster that has it would, and the Job is the very one that the chart's trial makes. So neither the chart nor the launcher moves alone. The rule over pods is judged by the trial's own pod, since the launcher makes none. That a real cluster judges so is a trial's to say.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use cel::extractors::This;
use cel::parser::Parser;
use cel::{Context, Value as Judged};
use firstorder_runner::testing::ClusterInMemory;
use firstorder_runner::{
    ClusterLauncher, ClusterPool, KindSession, Launcher as _, PoolName, Sessions, Toleration,
};
use serde_json::{Value, json};
use tokio::runtime::Builder;

use crate::made::claim_with;

/// What the chart is given for the example.
const VALUES: &str =
    include_str!("../../../../../../charts/firstorder-pool/ci/values/example.yaml");

/// What the chart renders with it, its rules of admission among them.
const RENDERED: &str =
    include_str!("../../../../../../charts/firstorder-pool/ci/rendered/example.yaml");

/// The Job that the chart's trial makes in a cluster that has the chart by those values.
const TRIAL: &str = include_str!("../../../../../../charts/firstorder-pool/ci/admission/job.yaml");

/// The pod that the trial makes, as a person who says that a Job owns it.
const POD: &str = include_str!("../../../../../../charts/firstorder-pool/ci/admission/pod.yaml");

/// Who makes each Job and each Secret, as a cluster names the runner's service account.
const RUNNER: &str = "system:serviceaccount:namespace-of-the-release:firstorder-pool-runner";

/// Who makes each pod of a Job, as a cluster names its own controller of Jobs.
const CONTROLLER: &str = "system:serviceaccount:kube-system:job-controller";

/// The schema of a Job at each version of Kubernetes whose schemas the repository keeps.
const SCHEMAS: [&str; 3] = [
    include_str!("../../../../../../tools/xtask/kubernetes/v1.33.0/job-batch-v1.json"),
    include_str!("../../../../../../tools/xtask/kubernetes/v1.36.0/job-batch-v1.json"),
    include_str!("../../../../../../tools/xtask/kubernetes/v1.37.0/job-batch-v1.json"),
];

/// Returns the text at `pointer` of `value`.
fn text(value: &Value, pointer: &str) -> String {
    let text = value.pointer(pointer).and_then(Value::as_str);
    text.unwrap_or_else(|| panic!("no text at {pointer}"))
        .to_owned()
}

/// Returns the object at `pointer` of `value`, whose every value is a text.
fn texts(value: &Value, pointer: &str) -> BTreeMap<String, String> {
    serde_json::from_value(value.pointer(pointer).unwrap().clone()).unwrap()
}

/// Returns what the example gives its sessions, as the chart's values say it. The key is the one that the trial's Job holds, which no value of the chart does.
fn sessions(values: &Value) -> Sessions {
    let kind = |kind: &str| {
        let given = values.pointer(&format!("/sessions/kinds/{kind}")).unwrap();
        KindSession {
            image: format!(
                "{}@{}",
                text(given, "/image/repository"),
                text(given, "/image/digest")
            ),
            account: format!("firstorder-pool-{kind}"),
            cpu: text(given, "/resources/cpu"),
            memory: text(given, "/resources/memory"),
            scratch: text(given, "/resources/scratch"),
            secrets: serde_json::from_value(given["secrets"].clone()).unwrap(),
        }
    };
    let taints = values.pointer("/sessions/tolerations").unwrap();
    let taints = taints.as_array().unwrap().iter().map(|taint| {
        let part = |name: &str| taint[name].as_str().map(str::to_owned);
        Toleration {
            key: part("key").unwrap(),
            operator: part("operator"),
            value: part("value"),
            effect: part("effect"),
        }
    });
    Sessions {
        build: kind("build"),
        investigate: kind("investigate"),
        runtime_class: Some(text(values, "/sessions/runtimeClassName")),
        node_selector: texts(values, "/sessions/nodeSelector"),
        tolerations: taints.collect(),
        annotations: texts(values, "/sessions/annotations"),
        program: text(values, "/controlPlane"),
        order_key: "the public half of the engine's key".to_owned(),
    }
}

/// Returns the Job and the Secret that the launcher makes for the first attempt of card 1, a session of `kind` of the longest turn, in the example's pool.
fn made(kind: &str) -> [Value; 2] {
    let values: Value = serde_saphyr::from_str(VALUES).unwrap();
    let runtime = Builder::new_current_thread().enable_time().build().unwrap();
    let cluster = ClusterInMemory::default();
    let pool = ClusterPool {
        namespace: text(&values, "/sessions/namespace"),
        pool: PoolName {
            organisation: text(&values, "/organisation").parse().unwrap(),
            id: text(&values, "/pool").parse().unwrap(),
        },
    };
    let asked_by = {
        let _within = runtime.enter();
        cluster.asked_by(pool)
    };
    let launcher = ClusterLauncher::over(runtime, asked_by, sessions(&values));
    let claim = claim_with(1, |order| {
        order["kind"] = json!(kind);
        order["limits"]["minutes"] = json!(240);
    });
    launcher.start(&claim).unwrap();
    let asked: [_; 2] = cluster.asked().try_into().unwrap();
    asked.map(|asked| asked.body)
}

/// Returns how many thousandths `quantity` is, as a cluster reads one.
fn thousandths(quantity: &str) -> i64 {
    let digits = quantity.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = match quantity.strip_prefix(digits).unwrap() {
        "m" => 1,
        "" => 1_000,
        "Ki" => 1_000 << 10,
        "Mi" => 1_000 << 20,
        "Gi" => 1_000 << 30,
        unit => panic!("the unit `{unit}` is not read here"),
    };
    digits.parse::<i64>().unwrap() * unit
}

/// Returns the message of the first expression of the rule `part` that `object`, made by `who`, does not meet, as a cluster refuses it with; none where it meets each.
fn refusal(part: &str, object: &Value, who: &str) -> Option<String> {
    let rendered: Vec<Value> = serde_saphyr::from_multiple(RENDERED).unwrap();
    let rule = rendered
        .iter()
        .find(|manifest| {
            manifest["kind"] == "ValidatingAdmissionPolicy"
                && manifest.pointer("/spec/matchConstraints/resourceRules/0/resources/0")
                    == Some(&json!(part))
        })
        .unwrap();
    let mut context = Context::default();
    context.add_function("quantity", |text: Arc<String>| thousandths(&text));
    context.add_function("compareTo", |This(this): This<i64>, other: i64| {
        this.cmp(&other) as i64
    });
    let request = json!({"userInfo": {"username": who}});
    context.add_variable("request", request).unwrap();
    context.add_variable("object", object.clone()).unwrap();
    let judge = |context: &Context, expression: &Value| {
        let expression = expression.as_str().unwrap();
        let parser = Parser::default().enable_optional_syntax(true);
        let read = parser.parse(expression).unwrap();
        let judged = Judged::resolve(&read, context);
        judged.unwrap_or_else(|error| panic!("{expression}: {error}"))
    };
    let mut variables = HashMap::<String, Judged>::new();
    for variable in rule["spec"]["variables"].as_array().into_iter().flatten() {
        context.add_variable_from_value("variables", variables.clone());
        let value = judge(&context, &variable["expression"]);
        variables.insert(text(variable, "/name"), value);
    }
    context.add_variable_from_value("variables", variables);
    let asked = rule["spec"]["validations"].as_array().unwrap();
    assert_ne!(asked.len(), 0);
    asked
        .iter()
        .find(|asked| judge(&context, &asked["expression"]) != Judged::Bool(true))
        .map(|asked| text(asked, "/message"))
}

/// The Job and the Secret of an attempt meet each line of the chart's rules of admission, whichever kind its session is of.
///
/// Scenario: the launcher of the example's pool starts a build, and an investigation, each of the longest turn; and each Job and each Secret is judged by the rules that the chart renders with the example's values, as made by the pool's runner.
///
/// Expected behavior:
/// - none is refused.
#[test]
fn the_job_that_is_made_meets_each_line_of_the_charts_rule() {
    for kind in ["build", "investigate"] {
        let [job, secret] = made(kind);
        assert_eq!(refusal("jobs", &job, RUNNER), None, "{kind}");
        assert_eq!(refusal("secrets", &secret, RUNNER), None, "{kind}");
    }
}

/// Each version of Kubernetes whose schemas the repository keeps knows every field of the Job that is made, and takes what it holds.
///
/// Scenario: the launcher of the example's pool starts a build, and its Job is held to the strict schema of a Job at each of those versions; and so is the same Job with a field that no version has.
///
/// Expected behavior:
/// - each takes the Job, and refuses the one with the other field.
#[test]
fn each_kept_schema_takes_the_job_that_is_made() {
    let [job, _] = made("build");
    let mut with_another = job.clone();
    with_another["spec"]["template"]["spec"]["another"] = json!(1);

    for schema in SCHEMAS {
        let schema = serde_json::from_str(schema).unwrap();
        let schema = jsonschema::validator_for(&schema).unwrap();
        let faults: Vec<_> = schema.iter_errors(&job).map(|f| f.to_string()).collect();
        assert_eq!(faults, Vec::<String>::new());
        assert!(!schema.is_valid(&with_another));
    }
}

/// A Job that differs from the one that is made is refused by the line that is for it, so that the rule is seen to be judged here: the same Job made by somebody else, and one with each of six fields changed.
///
/// Scenario: the Job of a build is judged as a person makes it; and, as the pool's runner makes it, with a pod that is given a token of the cluster, a root that can be written, one part of the processor more, a fifth hour, the Secret of another attempt as a volume, a name of another form, and an annotation more.
///
/// Expected behavior:
/// - each is refused, with the message that begins as the one beside it;
/// - one with half as many thousandths of a processor written as the same share is not.
#[test]
fn a_job_that_differs_is_refused_by_its_own_line() {
    let [job, _] = made("build");
    let with = |pointer: &str, value: Value| {
        let mut job = job.clone();
        *job.pointer_mut(pointer).unwrap() = value;
        job
    };
    let pod = "/spec/template/spec";
    let container = format!("{pod}/containers/0");
    let cpu = format!("{container}/resources/limits/cpu");
    let by_another = refusal("jobs", &job, "somebody");
    let changed = [
        (
            format!("{pod}/automountServiceAccountToken"),
            json!(true),
            "The Job's pod is given a token of the cluster's API",
        ),
        (
            format!("{container}/securityContext/readOnlyRootFilesystem"),
            json!(false),
            "The Job runs a container that can write its root",
        ),
        (
            cpu.clone(),
            json!("5"),
            "The Job runs a container whose limits are not those of its kind",
        ),
        (
            format!("{pod}/activeDeadlineSeconds"),
            json!(18_000),
            "The Job may run for longer than a turn may",
        ),
        (
            format!("{pod}/volumes/0/secret/secretName"),
            json!("fo-another"),
            "The Job mounts a Secret that is neither its attempt's own nor its kind's",
        ),
        (
            "/metadata/name".to_owned(),
            json!("session-1"),
            "The Job is not named as an attempt's Job is",
        ),
        (
            "/metadata/annotations".to_owned(),
            json!({"example.com/more": "1"}),
            "The Job or its pod carries an annotation that the chart does not list",
        ),
    ];

    let refused = by_another.unwrap();
    assert!(
        refused.starts_with("The Job is not made by the pool's runner"),
        "{refused}"
    );
    for (pointer, value, begins) in changed {
        let refused = refusal("jobs", &with(&pointer, value), RUNNER).unwrap_or_default();
        assert!(refused.starts_with(begins), "{pointer}: {refused}");
    }
    assert_eq!(refusal("jobs", &with(&cpu, json!("4000m")), RUNNER), None);
}

/// A pod is let in from the cluster's own controller of Jobs alone, whatever the pod says of who owns it.
///
/// Scenario: the pod of the chart's trial, which says that a Job owns it, is judged by the rule over pods as the cluster's controller of Jobs makes it, and then as the pool's runner does, and a person.
///
/// Expected behavior:
/// - the first is let in;
/// - the other two are refused, in the words that the trial's file waits for.
#[test]
fn a_pod_is_let_in_from_the_clusters_controller_of_jobs_alone() {
    let pod: Value = serde_saphyr::from_str(POD).unwrap();
    let waits_for = POD
        .lines()
        .find_map(|line| line.strip_prefix("# The cluster says: "));
    let waits_for = waits_for.unwrap();

    let by_the_controller = refusal("pods", &pod, CONTROLLER);
    let by_others = [RUNNER, "somebody"].map(|who| refusal("pods", &pod, who));

    assert_eq!(by_the_controller, None);
    for refused in by_others.map(Option::unwrap_or_default) {
        assert!(refused.starts_with(waits_for), "{refused}");
    }
}

/// The Job that the launcher makes is the one that the chart's trial makes, whole, but for the name that its attempt gives it: so what a trial shows of that one is so of this one.
///
/// Scenario: the launcher of the example's pool starts a build of the longest turn, and its Job is read beside `ci/admission/job.yaml` of the chart.
///
/// Expected behavior:
/// - the two are the same, once the name of each, which its own Secret has too, is left out.
#[test]
fn the_job_that_is_made_is_the_one_that_the_charts_trial_makes() {
    let trial: Value = serde_saphyr::from_str(TRIAL).unwrap();
    let [made, _] = made("build");

    let but_its_name = |job: &Value| -> Value {
        let name = text(job, "/metadata/name");
        serde_json::from_str(&job.to_string().replace(&name, "its name")).unwrap()
    };
    assert_eq!(but_its_name(&made), but_its_name(&trial));
}
