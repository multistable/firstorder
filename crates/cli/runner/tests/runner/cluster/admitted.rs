// SPDX-License-Identifier: Apache-2.0
//! The Job and the Secret that the launcher makes, held to what the chart of a pool lets in. Of each of the chart's rendered copies, the file of the sessions' values is taken as the program reads it, the Job is made of it, and that copy's own rule of admission judges the Job, expression by expression, as a cluster that has it would; and the Job is the very one that the chart's trial makes. So neither the chart nor the launcher moves alone. The file and the rule are made of one text, so what that text gives each kind of session is held to the chart's values themselves. The rule over pods is judged by the trial's own pod, since the launcher makes none. That a real cluster judges so is a trial's to say.

use std::collections::HashMap;
use std::sync::Arc;

use cel::extractors::This;
use cel::parser::Parser;
use cel::{Context, Value as Judged};
use firstorder_runner::testing::{ClusterInMemory, sessions};
use firstorder_runner::{ClusterLauncher, ClusterPool, Launcher as _, PoolName, Sessions};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use tokio::runtime::Builder;
use wire::flow::{SessionKind, SessionKinds};

use crate::made::claim_with;

/// What the chart renders with each file of its values, by the file's name: the example's first, by which its trial installs it.
const RENDERED: [(&str, &str); 3] = [
    (
        "example",
        include_str!("../../../../../../charts/firstorder-pool/ci/rendered/example.yaml"),
    ),
    (
        "values",
        include_str!("../../../../../../charts/firstorder-pool/ci/rendered/values.yaml"),
    ),
    (
        "yaml-words",
        include_str!("../../../../../../charts/firstorder-pool/ci/rendered/yaml-words.yaml"),
    ),
];

/// The example's values themselves, as a person gives them to the chart.
const VALUES: &str =
    include_str!("../../../../../../charts/firstorder-pool/ci/values/example.yaml");

/// The kinds of session, as an order names them.
const KINDS: [&str; 2] = ["build", "investigate"];

/// The Job that the chart's trial makes in a cluster that has the chart by the example's values.
const TRIAL: &str = include_str!("../../../../../../charts/firstorder-pool/ci/admission/job.yaml");

/// The pod that the trial makes, as a person who says that a Job owns it.
const POD: &str = include_str!("../../../../../../charts/firstorder-pool/ci/admission/pod.yaml");

/// Who makes each pod of a Job, as a cluster names its own controller of Jobs.
const CONTROLLER: &str = "system:serviceaccount:kube-system:job-controller";

/// Where a Job says whether its session's root is read alone.
const ROOT: &str = "/spec/template/spec/containers/0/securityContext/readOnlyRootFilesystem";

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

/// Returns `job` with `value` at `pointer`.
fn with(job: &Value, pointer: &str, value: Value) -> Value {
    let mut job = job.clone();
    *job.pointer_mut(pointer).unwrap() = value;
    job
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

/// The chart as it renders with one file of its values: each manifest.
pub(super) struct Chart(Vec<Value>);

impl Chart {
    /// Returns the chart as it renders with each file of its values, by the file's name.
    pub(super) fn each() -> [(&'static str, Self); 3] {
        RENDERED
            .map(|(name, rendered)| (name, Self(serde_saphyr::from_multiple(rendered).unwrap())))
    }

    /// Returns the chart as it renders with the example's values.
    fn example() -> Self {
        let [(_, example), ..] = Self::each();
        example
    }

    /// Returns the one manifest of `kind`.
    pub(super) fn one(&self, kind: &str) -> &Value {
        let mut of_the_kind = self.0.iter().filter(|manifest| manifest["kind"] == kind);
        let one = of_the_kind.next().unwrap();
        assert!(of_the_kind.next().is_none(), "more than one {kind}");
        one
    }

    /// Returns the container of the pool's runner.
    fn container(&self) -> &Value {
        let container = "/spec/template/spec/containers/0";
        self.one("Deployment").pointer(container).unwrap()
    }

    /// Returns what the runner is passed under `flag`.
    fn passed(&self, flag: &str) -> String {
        let words = self.container()["args"].as_array().unwrap();
        let mut from = words.iter().skip_while(|word| *word != flag);
        from.nth(1).unwrap().as_str().unwrap().to_owned()
    }

    /// Returns who makes each Job and each Secret, as a cluster names the service account to which the chart gives the right to.
    fn runner(&self) -> String {
        let bound = self.one("RoleBinding");
        let [namespace, name] =
            ["namespace", "name"].map(|part| text(bound, &format!("/subjects/0/{part}")));
        format!("system:serviceaccount:{namespace}:{name}")
    }

    /// Returns the file of the sessions' values, as the chart writes it.
    fn file(&self) -> String {
        text(self.one("ConfigMap"), "/data/sessions.json")
    }

    /// Returns what the pool's sessions are given: the values of that file, as the program reads them, and the address that the runner is given. The key is the one that every test gives, and the trial's Job holds, since the chart holds none.
    fn sessions(&self) -> Sessions {
        let variable = &self.container()["env"][0];
        assert_eq!(variable["name"], "FIRSTORDER_URL");
        Sessions {
            values: serde_json::from_str(&self.file()).unwrap(),
            program: text(variable, "/value"),
            ..sessions()
        }
    }

    /// Returns the Job and the Secret that the launcher makes for the first attempt of card 1, a session of `kind` of the longest turn, in the chart's pool.
    fn made(&self, kind: &str) -> [Value; 2] {
        let runtime = Builder::new_current_thread().enable_time().build().unwrap();
        let cluster = ClusterInMemory::default();
        let pool = ClusterPool {
            namespace: self.passed("--namespace"),
            pool: PoolName {
                organisation: self.passed("--organisation").parse().unwrap(),
                id: self.passed("--pool").parse().unwrap(),
            },
        };
        let asked_by = {
            let _within = runtime.enter();
            cluster.asked_by(pool)
        };
        let launcher = ClusterLauncher::over(runtime, asked_by, self.sessions());
        let claim = claim_with(1, |order| {
            order["kind"] = json!(kind);
            order["limits"]["minutes"] = json!(240);
        });
        launcher.start(&claim).unwrap();
        let asked: [_; 2] = cluster.asked().try_into().unwrap();
        asked.map(|asked| asked.body)
    }

    /// Returns the message of the first expression of the rule `part` that `object`, made by `who`, does not meet, as a cluster refuses it with; none where it meets each.
    fn refusal(&self, part: &str, object: &Value, who: &str) -> Option<String> {
        let over = "/spec/matchConstraints/resourceRules/0/resources/0";
        let mut rules = self.0.iter().filter(|manifest| {
            manifest["kind"] == "ValidatingAdmissionPolicy"
                && manifest.pointer(over) == Some(&json!(part))
        });
        let rule = rules.next().unwrap();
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
}

/// The Job and the Secret of an attempt meet each line of the chart's rules of admission, whichever kind its session is of, and whatever values the chart is given: what a Job is made of is one file, which the chart writes and the program reads, and the rule is made of the same values.
///
/// Scenario: for each file of the chart's values, the launcher of its pool starts a build, and an investigation, each of the longest turn, by the sessions' values as the chart renders them; and each Job and each Secret is judged by the rules that it renders beside them, as made by the service account to which it gives the right to.
///
/// Expected behavior:
/// - none is refused.
#[test]
fn the_job_that_is_made_meets_each_line_of_the_charts_rule() {
    for (values, chart) in Chart::each() {
        let runner = chart.runner();
        for kind in KINDS {
            let [job, secret] = chart.made(kind);
            let judged = |part, made| chart.refusal(part, made, &runner);
            assert_eq!(judged("jobs", &job), None, "{values}: {kind}");
            assert_eq!(judged("secrets", &secret), None, "{values}: {kind}");
        }
    }
}

/// Each kind of session is given what the chart's values give that kind, and nothing of the other's: the Job and the rule are made of one text, so a value that the chart took from the wrong place is the same in both, and neither refuses the other.
///
/// Scenario: the example's values are read as they are written, and beside them the file of the sessions' values that the chart renders of them. They give each kind an image, a share of a machine and a list of Secrets, none of which is the other kind's or the chart's own.
///
/// Expected behavior:
/// - the file gives each kind the service account of its name, and the image, the processor, the memory, the scratch space, the Secrets and the root that its values say, and nothing else.
#[test]
fn each_kind_of_session_is_given_what_the_charts_values_give_it() {
    let values: Value = serde_saphyr::from_str(VALUES).unwrap();
    let SessionKinds { build, investigate } = Chart::example().sessions().values.kinds;

    for (kind, written) in KINDS.into_iter().zip([build, investigate]) {
        let given = &values["sessions"]["kinds"][kind];
        let image = ["/image/repository", "/image/digest"].map(|part| text(given, part));
        let expected = SessionKind {
            account: format!("firstorder-pool-{kind}"),
            image: Some(image.join("@")),
            cpu: text(given, "/resources/cpu"),
            memory: text(given, "/resources/memory"),
            scratch: text(given, "/resources/scratch"),
            secrets: serde_json::from_value(given["secrets"].clone()).unwrap(),
            writable_root: given["writableRoot"] == true,
        };
        assert_eq!(written, expected, "{kind}");
    }
}

/// A session may write its root where the chart's values let its kind, and nowhere else: its Job says so, and the rule goes by the account of the kind, so that no other kind's is let in.
///
/// Scenario: for each file of the chart's values, the Job of each kind is made, and is judged as one whose session may write its root, and as one whose session may not. The example's values let an investigation, and no file lets any other.
///
/// Expected behavior:
/// - the Job of that one kind writes its root, and is let in either way;
/// - every other reads it alone, and is refused where it writes it, by the line that is for it.
#[test]
fn a_session_writes_its_root_where_the_charts_values_let_its_kind() {
    for (values, chart) in Chart::each() {
        let runner = chart.runner();
        for kind in KINDS {
            let may = (values, kind) == ("example", "investigate");
            let [job, _] = chart.made(kind);
            let judged = [true, false]
                .map(|alone| chart.refusal("jobs", &with(&job, ROOT, json!(alone)), &runner));
            let [read_alone, written] = judged.map(Option::unwrap_or_default);

            assert_eq!(job.pointer(ROOT), Some(&json!(!may)), "{values}: {kind}");
            assert_eq!(read_alone, "", "{values}: {kind}");
            let begins = "The Job runs a container that can write its root";
            let refused = written.starts_with(begins);
            assert_eq!(refused, !may, "{values}: {kind}: `{written}`");
        }
    }
}

/// What the chart is given none of is in no Job, and is never written there as an empty value, which a cluster refuses; and a kind that is given no image runs that of the pool's runner itself, as a scripted turn.
///
/// Scenario: the launcher of the pool that the chart's own values render starts a build, and an investigation.
///
/// Expected behavior:
/// - each runs the image of the runner's own container, by the word `scripted-turn`;
/// - the pod of each has no runtime class, no label of a node and no toleration, and neither it nor its Job has an annotation.
#[test]
fn what_the_chart_is_given_none_of_is_in_no_job() {
    let [_, (_, chart), _] = Chart::each();

    for kind in KINDS {
        let [job, _] = chart.made(kind);

        let pod = &job["spec"]["template"]["spec"];
        let container = &pod["containers"][0];
        assert_eq!(container["image"], chart.container()["image"], "{kind}");
        assert_eq!(container["args"], json!(["scripted-turn"]), "{kind}");
        for left_out in ["runtimeClassName", "nodeSelector", "tolerations"] {
            assert_eq!(pod.get(left_out), None, "{kind}: {left_out}");
        }
        for metadata in ["/metadata", "/spec/template/metadata"] {
            let metadata = job.pointer(metadata).unwrap();
            assert_eq!(metadata.get("annotations"), None, "{kind}");
        }
    }
}

/// The pod of the pool's runner carries the digest of the sessions' values, so that an upgrade that changes nothing else starts it again: a cluster starts nothing again for a changed file, and a runner that holds the values of before makes Jobs that the new rule refuses.
///
/// Scenario: what the chart renders with each file of its values: the file of the sessions' values, and the Deployment's pod.
///
/// Expected behavior:
/// - the annotation `checksum/sessions` of each pod is the sha256 of the file beside it.
#[test]
fn the_runners_pod_carries_the_digest_of_the_sessions_values() {
    for (values, chart) in Chart::each() {
        let digest = hex::encode(Sha256::digest(chart.file()));

        let pod = &chart.one("Deployment")["spec"]["template"]["metadata"];
        assert_eq!(pod["annotations"]["checksum/sessions"], digest, "{values}");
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
    let [job, _] = Chart::example().made("build");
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
    let chart = Chart::example();
    let runner = chart.runner();
    let [job, _] = chart.made("build");
    let pod = "/spec/template/spec";
    let container = format!("{pod}/containers/0");
    let cpu = format!("{container}/resources/limits/cpu");
    let by_another = chart.refusal("jobs", &job, "somebody");
    let changed = [
        (
            format!("{pod}/automountServiceAccountToken"),
            json!(true),
            "The Job's pod is given a token of the cluster's API",
        ),
        (
            ROOT.to_owned(),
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
        let changed = with(&job, &pointer, value);
        let refused = chart.refusal("jobs", &changed, &runner).unwrap_or_default();
        assert!(refused.starts_with(begins), "{pointer}: {refused}");
    }
    let as_much = with(&job, &cpu, json!("4000m"));
    assert_eq!(chart.refusal("jobs", &as_much, &runner), None);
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

    let chart = Chart::example();
    let by_the_controller = chart.refusal("pods", &pod, CONTROLLER);
    let by_others = [&*chart.runner(), "somebody"].map(|who| chart.refusal("pods", &pod, who));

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
    let [made, _] = Chart::example().made("build");

    let but_its_name = |job: &Value| -> Value {
        let name = text(job, "/metadata/name");
        serde_json::from_str(&job.to_string().replace(&name, "its name")).unwrap()
    };
    assert_eq!(but_its_name(&made), but_its_name(&trial));
}
