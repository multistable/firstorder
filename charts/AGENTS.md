The Helm charts that install the program in a cluster.

Each folder here that holds a `Chart.yaml` is a chart. No check of this member reaches a cluster: each holds a chart to what it renders, with the pinned helm, kubeconform and ast-grep.

## Rules

- **Each chart's values have a schema in which every object closes, and every file of its values passes it,** so that a value that is misspelt, or that the chart does not take, is refused before an install. Held by CHART-001.
- **Each chart keeps, under `ci/refused/`, values that it must refuse, each with the words that helm refuses it with,** so that the schema is seen to refuse what it is for. Held by CHART-002.
- **Each chart renders with each file of its values, and keeps, under `ci/rendered/`, what it renders with each, and the rules that read manifests read those rendered copies,** so that a change to a template shows in review what it changes in every manifest. Held by CHART-004; `cargo xtask charts rendered --write` writes them.
- **Every manifest that a chart renders passes the strict schema of its kind, at each version of Kubernetes whose schemas are kept,** so that what a cluster would refuse is found with no cluster. Held by CHART-003, and `cargo xtask explain CHART-003` says what it does not see.
- **No chart renders a Secret, and every image is named by its digest,** so that no value of a release is a secret, and no tag moves under an install. Held by CHART-005 and CHART-006.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`../tools/xtask/kubernetes/`](../tools/xtask/kubernetes/): the kept schemas, a folder for each version of Kubernetes and a file for each kind that a chart renders, `<kind>[-<group>]-<version>.json`. Add a kind's schema at every version, from the commit of the schema project that [`../REUSE.toml`](../REUSE.toml) names.

## Language

Owns:

- **chart**: a folder here that holds a `Chart.yaml`, with its templates, its `values.yaml` and its schema of values, `values.schema.json`.
- **file of values**: `values.yaml`, or a file `<name>.yaml` under a chart's `ci/values/`, other than `values.yaml`, which is laid over `values.yaml`, by whose name a rendered copy is kept.
- **refused values**: a file `<name>.yaml` under a chart's `ci/refused/`, laid over `values.yaml`, that the chart must refuse, with a line `# Helm says: <words>`, the words that helm refuses it with.
- **rendered copy**: the file under a chart's `ci/rendered/`, by the name of a file of values, that holds what the chart renders with it.
- **manifest**: one object of Kubernetes that a chart renders, of one kind; a rendered copy holds the chart's manifests, and the check `manifests` holds each to its kept schema.
- **kept schema**: the strict JSON schema of one kind of manifest at one version of Kubernetes, under `tools/xtask/kubernetes/`.

## Commands

```sh
cargo xtask verify --member charts  # every check of the charts
cargo xtask charts rendered --write  # writes each rendered copy as the chart renders it now
```
