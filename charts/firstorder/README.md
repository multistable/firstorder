# The chart of a cell

This Helm chart runs a cell's control plane: the program serving, as its two parts, the front and the engine, which [the threat model](../../docs/security/threat-model.md) defines. firstorder is not ready for use, and no release of this chart is published. The chart is written ahead of the program: the commands that it runs are not all built yet, and [what it assumes](#what-it-assumes) says which.

```sh
helm template firstorder charts/firstorder --values cell.yaml
```

## What it runs

Two Deployments of one image, each with a service account of its own:

- **The front**, `serve --part front`, which answers requests. It listens on `front.port`, on every IPv4 address of its pod and on no IPv6 one, and its Service, of the same name and port, reaches it inside the cluster. It serves its metrics, `/metrics`, on a port of their own, `front.metricsPort`, which neither its Service nor the Ingress names. `front.replicas` of it run. Its probes ask its port: whether it has started and whether it lives, at `/healthz`, which asks nothing of the database, so that a database that is away restarts no front; and whether it is ready, at `/readyz`, which does, so that a front that cannot reach its database is given no request. A start may take the 30 seconds that the program waits for its database, and the probe of its start waits 60.
- **The engine**, `serve --part engine`, which advances cards and acts outside. It listens on nothing, and has no Service, no port, no probe and no metrics. Two of it run: one holds the engine's lease and acts, and the other waits to take it. Since no probe can ask it, a roll-out counts a new engine as available only once it has run for 60 seconds, longer than the 30 that the program waits for its database before it ends, and stops no engine before a new one is available.

What keeps them up: the pods of each part are spread over the cluster's nodes, no two of one roll-out on one node where the cluster has a node for each, so that, with two or more of a part, a node that is lost leaves one of it at the least, and with one front, which `front.replicas` may give, a drain or a lost node takes it until it is placed again; and a disruption budget for each part lets a drain take one of its pods at a time, and a pod that is not ready all the same, so that one that never starts holds up no drain. Each pod asks for the share of the processor and the memory that `<part>.resources` gives, and memory asked for is memory's limit, so that no request is above its limit, and a pod is stopped past it; no limit is put on the processor.

Before them, at each install and upgrade, **the job before a roll-out**, `migrate`, under a service account of its own. It brings the database's tables to the program's shape, and makes each organisation of `organisations` that is missing, with its first admin. It is a hook of Helm: where it fails, the release fails and no Deployment changes. Its service account and the list of organisations that it reads are hooks too, made just before it, and the last job is kept until the next roll-out's replaces it. Helm removes none of the three when the release is removed: a hook is no object of the release, and each is kept until the next roll-out replaces it, since a hook deleted sooner would take the job's own lines with it.

Each pod runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with a root that it cannot write, no capability, the runtime's default system calls, and no token of the cluster's API.

**The names are fixed.** The objects of a release are named after it, as `<release>-front`, `<release>-engine` and `<release>-migrate`, and no value changes that. A role of the cloud is bound to a service account by its namespace and its name, so whoever gives each part its role of the cloud names these three service accounts.

## The way in

An Ingress, `ingress.enabled`, takes `host` over TLS, with the certificate of the Secret `ingress.secret`, which exists, to the front's Service at its port `http` alone, so that no way in reaches the front's metrics. A cluster that publishes hosts in its own way turns it off, and points its own at the front's Service.

The chart renders no route of the Gateway API. A route's kind is no kind of Kubernetes' own, the charts' checks keep the strict schemas of Kubernetes' own kinds alone, and they refuse a manifest of a kind whose schema is not kept (CHART-003), so a route waits until they keep one for its kind.

## The database

The chart takes the database's address, the certificate of the authority that signs its server's, and the cell's three database roles, and makes no database role, no database and no Secret: each is the deployment's.

- **The address** asks for TLS that checks the server's name, `sslmode=verify-full`, and names no user and no password. Each workload logs in at it as its own database role, with the authority's certificate, which is mounted from a ConfigMap that exists, as its `sslrootcert`.
- **Each workload logs in as its own database role, and is given no other's login:** the job before a roll-out as the migrations' database role, which owns the tables, the front as the front's, and the engine as the engine's. The job names the front's database role and the engine's to the migrations. The render fails where two database roles are given one name, or read their passwords from one key of one Secret.
- **A database role logs in by one of two forms.** By `password`, read from a Secret that exists, into the one workload that logs in as the database role. Or by `token`, which the program makes for each connection through the identity of the workload's own service account, which the deployment lets log in as the database role: `token: {}`. Since a file of values is laid over `values.yaml`, whose logins are by password, a file of values that switches a database role's login to `token` also sets that database role's `password` to null, as `ci/values/cell.yaml` does.

## The values

`values.schema.json` refuses any other key, and `ci/refused/` keeps what it refuses.

| Value | What it is | Who sets it | In `values.yaml` |
|---|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | whoever deploys from another registry | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. | whoever packages the chart for a release | 64 zeros, which name no image |
| `host` | The host that the cell is reached at from outside the cluster, which the Ingress names: a name of the DNS, and never an address. | whoever deploys | a host in `.invalid` |
| `front.replicas` | How many fronts run: one at least. | whoever deploys | 2 |
| `front.port` | The port that the front listens on and that its Service names: 1024 or more, since the program runs with no capability. | whoever deploys | 7171 |
| `front.metricsPort` | The port of the front's metrics, which neither its Service nor the Ingress names: 1024 or more, and not `front.port`. | whoever deploys | 7172 |
| `front.resources`, `engine.resources`, `migrate.resources` | What each pod asks for: `cpu` and `memory`, as Kubernetes writes them. The chart writes `memory` as both the memory asked for and its limit. | whoever deploys | `100m`, `256Mi` |
| `ingress.enabled` | Whether the chart renders the Ingress. | whoever deploys | `true` |
| `ingress.className` | The IngressClass that takes the Ingress: where it is not given, the cluster's default class does. | whoever deploys | not given |
| `ingress.secret` | The Secret that exists, of type `kubernetes.io/tls`, that holds the host's certificate and its key. | whoever deploys | `firstorder-tls` |
| `database.address` | `postgres://<host>[:<port>]/<database>?sslmode=verify-full`, and nothing more. | whoever deploys | a host in `.invalid` |
| `database.authority` | The ConfigMap, `configMap`, and its key, `key`, that hold the authority's certificate in PEM. | whoever deploys | `firstorder-database-authority`, `ca.pem` |
| `database.roles.<role>.name`, for `migrations`, `front` and `engine` | The database role's name, which the deployment made. A cell's database roles are its own, since two cells may share one server. | whoever deploys | `firstorder_<role>` |
| `database.roles.<role>.login` | `password`, with its Secret's `secret` and `key`, or `token: {}`: one of the two. | whoever deploys | a password from the Secret `firstorder-database-<role>`, key `password` |
| `organisations` | A list of the cell's organisations, each its `id`, as `example`, and its first admin's email address, `admin`. | whoever deploys | none |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. Whoever packages the chart for a release writes over it, in `values.yaml`, the digest of the image that the same release built, and the release's version over `version` in `Chart.yaml`, so that one version of the chart names one build of the program. No step packages the chart yet, and neither is written in the tree. Likewise the cell's host and the database's end in `.invalid`, which never resolves, and no ConfigMap or Secret that `values.yaml` names exists until a deployment makes it, so that no pod that logs in starts and no certificate is served for the host.

## What it assumes

What the chart passes to the program, flag by flag, and whether `main` has it:

| The chart passes | Built |
|---|---|
| `serve` | yes |
| `--listen 0.0.0.0:<front.port>`, to the front | yes: the program listens on the loopback address where it is not told |
| `/healthz` and `/readyz` on the front's port, which its probes ask | yes |
| `--metrics 0.0.0.0:<front.metricsPort>`, to the front: `/metrics` alone, on a listener of its own | no |
| `--part front`, `--part engine` | no |
| no `--policy` | no: `serve` asks for one today |
| `--database <address>`, to each part and to `migrate`, with the database role's name as its user | yes, to `serve` |
| `sslmode=verify-full` and `sslrootcert=<path>` in the address | no: the program refuses an address that asks for TLS |
| the variable `PGPASSWORD`, to a workload whose database role logs in by password | yes |
| `--database-login password`, `--database-login token`, to each part and to `migrate` | no |
| `migrate` | no |
| `--front-role <name>`, `--engine-role <name>`, to `migrate` | no |
| `--organisations <file>`, to `migrate`: a list of JSON, each with its `id` and its `admin` | no |

What the program checks, and the schema cannot: `migrate` refuses two organisations of one id when it reads them. That is not built either.

A login by `token` needs the region in which the program signs its token, and the chart passes none: it is assumed that the program finds it in the workload's own environment, or that `token` takes it as a value, which it can grow to since it is closed and empty now, as the program's reader of the login decides. That is not built either.

Today's `serve` therefore does not run under the chart. What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept. That a pod starts is proved only by a cluster.

## What it does not render

The chart makes no Secret, and names every image by its digest. It renders no route of the Gateway API, no network policy and no key.
