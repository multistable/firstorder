The Helm charts that install the program in a cluster.

Each folder here that holds a `Chart.yaml` is a chart. No check here reaches a cluster: all but `placeholders` hold a chart to what it renders, with the pinned helm, kubeconform and ast-grep.

## Rules

- **Each chart's values have a schema in which every object closes, and every file of its values passes it,** so that a value that is misspelt, or that the chart does not take, is refused before an install. Held by CHART-001.
- **Each chart keeps, under `ci/refused/`, values that it must refuse, each with the words that helm refuses it with,** so that the schema is seen to refuse what it is for. Held by CHART-002.
- **Each chart renders with each file of its values, and keeps, under `ci/rendered/`, what it renders with each, and the rules that read manifests read those rendered copies,** so that a change to a template shows in review what it changes in every manifest. Held by CHART-004; `cargo xtask charts rendered --write` writes them.
- **Every manifest that a chart renders passes the strict schema of its kind, at each version of Kubernetes whose schemas are kept,** so that what a cluster would refuse is found with no cluster. Held by CHART-003, and `cargo xtask explain CHART-003` says what it does not see.
- **Each refusal that a trial expects is a message of the chart's rule of admission, and its Job is the one that the pool's runner makes of the chart's own file,** so that none moves alone. Held by [`admission.rs`](../tools/xtask/src/checks/charts/values/tests/admission.rs), and by the runner's [`admitted.rs`](../crates/cli/runner/tests/runner/cluster/admitted.rs).
- **No chart renders a Secret, and every image is named by its digest,** so that no value of a release is a secret, and no tag moves under an install. Held by CHART-005 and CHART-006.
- **No chart gives a secret as a text, in its values or in what it renders of them:** a value names the Secret of the cluster and its key, as `secret` and `key`, so that no install runs on a secret that the chart shipped. Held by SEC-002, by the names of keys; `cargo xtask explain SEC-002` says what it does not see.
- **Each Deployment's and Job's pods are selected by one network policy of their namespace, by exactly their labels, which names both ways: in at the ports that their containers name alone, from peers named by labels, and nothing where they name none; out at named ports, the resolver's among them, and the database's where a container is given one, to named destinations; and a namespace that the chart makes, and in which it renders neither, has one network policy and no other, which selects every pod there, names both ways, lets nothing in, and lets out so too; and no manifest is a `List`, which would hide what it holds,** so that who reaches what, as a chart's page says it, is held of what it renders. Held by CHART-007, over the rendered copies; `cargo xtask explain CHART-007` says what it does not see.
- **Each workload that takes a cloud role reaches the one address at which EKS Pod Identity hands a pod the role of its own service account, `169.254.170.23` at port 80; and a range that the front, the engine or a session reaches outside, where it holds the node's metadata address, `169.254.169.254`, leaves it out,** so that a pod is handed its own role, and not its node's. The three workloads of a cell and a pool's sessions reach the first, which is no value; the pool's runner takes no cloud role, and its policy does not name it. No rule holds that: a rendered copy shows it, to a review. Each chart's schema refuses a range of `network.outside` or `front.signIn.outside`, a cell's, or of `sessions.outside`, a pool's, that holds the second and does not leave it out by an `except`, as its refused values show; it asks this of no other range.
- **A merge publishes each chart, and `packaging/README.md` links its page,** so that each is told of. Held by `placeholders`.
- **What both charts have, a helper of their templates, a definition of their schemas or the schema of `image`, is one text: [`firstorder/`](firstorder/README.md)'s is the source, and [`firstorder-pool/`](firstorder-pool/README.md)'s is a copy,** so that a mend of one is never left out of the other. A copy is made whole and under the same name, a helper's behind its own chart's prefix, `firstorder.` or `firstorder-pool.`, and a change to one is made to both in the same change. A description, and the comment above a helper, are each chart's own; and the helper `pod` differs by the one line that keeps the token of the cluster's API from a cell's pods, which the pool's runner mounts. Held by `what_both_charts_have_is_one_text`, in [`shared.rs`](../tools/xtask/src/checks/charts/values/tests/shared.rs), which finds what both have by its name, so that what both come to have later is held as it lands, and whose head says what it does not see, and what is added to its lists.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`firstorder/`](firstorder/README.md): the chart of a cell's control plane.
- [`firstorder-pool/`](firstorder-pool/README.md): the chart of a pool: its runner, and its sessions' namespace.
- [`../tools/xtask/kubernetes/`](../tools/xtask/kubernetes/): the kept schemas, a folder for each version of Kubernetes and a file for each kind that a chart may render, `<kind>[-<the first label of its group>]-<version>.json`, as `role-rbac-v1.json`. Add a kind's schema at every version, from the commit of the schema project that [`../REUSE.toml`](../REUSE.toml) names.

## Language

Owns:

- **chart**: a folder here that holds a `Chart.yaml`, with its templates, its `values.yaml` and its schema of values, `values.schema.json`.
- **file of values**: `values.yaml`, or a file `<name>.yaml` under a chart's `ci/values/`, other than `values.yaml`, which is laid over `values.yaml`, by whose name a rendered copy is kept.
- **refused values**: a file `<name>.yaml` under a chart's `ci/refused/`, laid over `values.yaml`, that the chart must refuse, with a line `# Helm says: <words>`, the words that helm refuses it with.
- **trial**: to make, on a cluster that is kept for it, what each file under a chart's `ci/admission/` holds: what the chart's rule of admission lets in, or refuses, with a line `# The cluster says: <words>`, how its message begins.
- **rendered copy**: the file under a chart's `ci/rendered/`, by the name of a file of values, that holds what the chart renders with it.
- **manifest**: one object of Kubernetes that a chart renders, of one kind; the check `manifests` holds each to its kept schema.
- **kept schema**: the strict JSON schema of one kind of manifest at one version of Kubernetes.
- **cell**: one deployment of the control plane with its database, as [the threat model](../docs/security/threat-model.md) states it: "One deployment of it, with its database, is a cell, and whoever runs a cell is its operator." Built today: `serve --part front` and `serve --part engine`, run on one database, are one, and `up` alone is. The chart [`firstorder/`](firstorder/README.md) renders a cell's control plane.
- **part (of `serve`)**: one of the two parts that the control plane is, as [the record of the two planes](../docs/decisions/2026-12-23-two-planes-and-work-pulled-by-a-pool.md) states them: "The control plane is two parts, each with its own database role." They are the front and the engine (as a part), each a Deployment of the chart `firstorder/`. The front logs in as the callers' database role, and the engine as the platform's, as the chart's page says under [the database](firstorder/README.md#the-database). Built today: `serve --part` runs the one that it names, and is refused where it names none; `up` runs both in one process, each on connections of its own.
- **the front**: the part that answers requests, as the same record states it: "The front answers requests." It is `serve --part front`, the one part that the way in reaches. Built today: the chart `firstorder/` renders it, and the program runs it alone, and takes all that the chart passes it, as [that chart's page](firstorder/README.md) says.
- **the engine (as a part)**: the part in which the engine runs, as the same record states it: "The engine advances cards and acts outside, and nothing reaches it." It is `serve --part engine`, and each pod of its Deployment runs one engine, flow's. Built today: as the front is, but for what is passed for a secret of the forge's app, which it does not take.
- **the job before a roll-out**: the Job `migrate`, which a release runs at each install and upgrade, before any Deployment changes, under a service account of its own: it brings the database's tables to the program's shape, and makes each organisation of `organisations` that is missing, with its first admin, as [that chart's page](firstorder/README.md) says. Built today: the chart `firstorder/` renders it, and the program has `migrate`, which takes all that the chart passes it; `serve` runs no migration, and refuses a database that lacks one.
- **sessions' namespace**: the namespace of a cluster in which each attempt of a pool's sessions is to run, apart from the release's own, in which the pool's runner is. Built today: the chart [`firstorder-pool/`](firstorder-pool/README.md) renders it, with what its pods reach, what it holds at once, what the pool's runner may do there and which Jobs the cluster refuses there, and no program starts anything in it.

Reads from [`flow.md`](../docs/spec/flow.md): engine, which a part runs; and pool and runner (of a pool), whose chart is [`firstorder-pool/`](firstorder-pool/README.md), with session, turn, attempt and work order; from [`access.md`](../docs/spec/access.md): kind (of session); from [`pg`'s hub](../crates/utils/pg/AGENTS.md): database role; and from [the security architecture](../docs/security/architecture.md): admission, the rule by which a cluster refuses a session's Job, and egress, a pool's one way out. Each keeps its owner's sense.

## Commands

```sh
cargo xtask verify --member charts  # every check of the charts
cargo xtask charts rendered --write  # writes each rendered copy as the chart renders it now
```
