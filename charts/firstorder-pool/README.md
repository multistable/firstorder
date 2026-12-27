# The chart of a pool

This Helm chart is for the cluster in which an organisation's sessions run. A [pool](../../docs/spec/flow.md#language) is where turns run, here one namespace of a cluster, and its runner is to take each attempt from the control plane and start it there: [the decision record of the two planes](../../docs/decisions/2026-12-23-two-planes-and-work-pulled-by-a-pool.md) says why work is pulled so. What this chart sets is set in the cluster, and nothing that the control plane says changes it.

firstorder is not ready for use, and no release of this chart is published. The chart is written ahead of the program, and holds the pool's runner alone: [what it cannot do yet](#what-it-cannot-do-yet) comes first.

```sh
helm template pool charts/firstorder-pool --values pool.yaml
```

## What it cannot do yet

- **It runs no session.** The program of a pool's runner does not exist: the program has no command `pool run`. So the Deployment that the chart renders does not start one.
- **It makes no place for sessions.** It renders no namespace for them, no quota, no service account for a kind of session and no network policy of theirs, and it takes no value for any. It gives the pool's runner no right to make a Job, so one that ran could start no attempt.
- **It refuses no Job.** The rule by which the cluster refuses a session's Job that is not what the pool's runner makes, [admission](../../docs/security/architecture.md#the-sandbox-and-what-a-pool-says-of-itself), is not rendered. Such a rule is a list of expressions that a cluster judges, and no check of this repository evaluates one: a rendered rule would show what it says, and never that it refuses.
- **It gives a pool no egress,** its one way out, which [the security architecture](../../docs/security/architecture.md#the-egress-one-way-out) designs and no build has. Until a pool has one, a session's pod holds a forge token and the model's key, which whatever runs in the pod can use, and can reach any outside address at port 443: a network policy of Kubernetes' own names addresses and never hosts, so it holds no session to a list of hosts.

## What it runs

One Deployment, **the pool's runner**, `pool run`, with a service account of its own. A pool has one active runner, so one runs, and no value changes that; a roll-out starts the new one before it stops the old one. It listens on nothing, and has no Service, no port and no probe, so a roll-out counts a new one as available only once it has run for 60 seconds, and one that ends as it starts replaces none. A node that is drained or lost takes the pool's runner with it, until the cluster places it again.

Its pod asks for the share of the processor and the memory that `runner.resources` gives, and memory asked for is memory's limit, so that no request is above its limit, and a pod is stopped past it; no limit is put on the processor. It runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with no capability and the runtime's default system calls; and, which the profile does not ask for, with a root that it cannot write.

**It mounts the token of the cluster's API,** since a pool's runner is what makes a Job for each attempt. The chart gives its service account no right, in any namespace, so with that token it does what the cluster lets every service account do, and no more.

**The names are fixed.** The objects of a release are named after it, as `<release>-runner`, and no value changes that. The token that the cluster issues to a service account names it by its namespace and its name, so whoever says which token is the pool's names this one. A release is one pool.

## How it proves whose pool it is of

`identity` takes one of two forms, and never both:

- **`workload: {}`**, a token that the cluster issues to the service account of the pool's runner. It lasts an hour, the cluster renews it, and its audience is `firstorder:<organisation>/pool/<pool>`, so that it proves this one pool and nothing else. The control plane checks it against the keys that the cluster's issuer publishes, so it must be able to reach that issuer. Nothing secret is given to the pool.
- **`token`**, a pool token, from one key of a Secret that exists, for a cluster whose issuer the control plane cannot reach. Since a file of values is laid over `values.yaml`, whose form is `workload`, a file of values that takes `token` also sets `workload` to null, as `ci/values/example.yaml` does.

The key that the pool's runner checks each work order's signature against, `orderKey`, comes from a ConfigMap that exists. The deployment puts it there, and the control plane never hands it out, so that a front that was taken over cannot change which orders the pool takes.

## Who reaches what

A network policy names both ways, so that nothing that it does not name reaches the pool's runner, and the pool's runner reaches nothing that it does not name.

- **Nothing reaches the pool's runner.**
- **It reaches** the cluster's resolver of names, `network.resolver`, at port 53; the ranges of the control plane, `network.controlPlane`, at the port of the address `controlPlane`, 443 where it names none; and the ranges of the cluster's API, `network.clusterApi`, at its port. It reaches nothing else. Where those ranges are the control plane's own and the API's own, that leaves out the forge, the model, and the address by which a cloud hands a pod its role, since the pool's runner calls nothing of a cloud's.
- **The policy names addresses and never hosts,** so the pool's runner reaches whatever answers in the ranges of `network.controlPlane` at that port; where they are every public address at 443, the forge and the model's API are among them. A control plane with fixed addresses is given by them alone. One with none is given as every address but the private ranges, and then the pool's runner, which holds the token of the cluster's API and the one that proves the pool, can send either to any public address at that port.

The resolver is named by the labels of its namespace and of its pods, one of each at least, since a selector of none selects every namespace or every pod. A cluster that resolves names on each node, and not in pods, may answer none under this policy. The control plane and the cluster's API are named by ranges of IPv4 addresses. Some clusters judge a call to their API by the address and port of the API's Service, and others by those of the server behind it: `network.clusterApi` holds what the cluster judges by, and only a call from the cluster shows which it is.

The same is so of a control plane in the pool's own cluster, which is called at that cluster's way in: some clusters judge the call by the address and port of the way in's Service, and others by those of the pod behind it. `network.controlPlane` can hold either's addresses, but the policy opens the port of `controlPlane` alone. So where the cluster judges by the pod, such a pool works only where the two ports are one, or where the way in's Service also answers at its pods' port and `controlPlane` names that port.

## The values

`values.schema.json` refuses any other key, and `ci/refused/` keeps values that it refuses. Whoever deploys the pool sets each value but the image's digest.

| Value | What it is | In `values.yaml` |
|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. Whoever packages the chart for a release sets it. | 64 zeros, which name no image |
| `controlPlane` | The control plane's address, `https://<host>[:<port>]`, over TLS alone. | a host in `.invalid` |
| `organisation` | The id of the organisation whose pool it is. | `example` |
| `pool` | The pool's id. | `example` |
| `identity` | `workload: {}`, or `token`, with its Secret's `secret` and `key`: one of the two. | `workload: {}` |
| `orderKey` | The ConfigMap, `configMap`, and its key, `key`, that hold the key that work orders are checked against. | `firstorder-order-key`, `order-key` |
| `runner.resources` | What the pod of the pool's runner asks for: `cpu` and `memory`, as Kubernetes writes them. | `100m`, `256Mi` |
| `network.resolver` | The labels of a namespace, `namespace`, and of its pods, `pods`. | the cluster's own resolver |
| `network.controlPlane` | The ranges of the control plane's addresses, each a `cidr` and what it leaves out, `except`, one at least, reached at the port of `controlPlane`. The policy names addresses and never hosts, so the pool's runner reaches whatever answers in these ranges at that port; where they are every public address at 443, the forge and the model's API are among them. | a range kept for documentation |
| `network.clusterApi` | The ranges of the addresses of the cluster's API, `ranges`, one at least, and its port, `port`. | a range kept for documentation, and 443 |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. Whoever packages the chart for a release writes over it, in `values.yaml`, the digest of the image that the same release built, and the release's version over `version` in `Chart.yaml`. No step packages the chart yet, and neither is written in the tree. Likewise the control plane's host ends in `.invalid`, which never resolves; no ConfigMap of the name that `values.yaml` gives exists until a deployment makes it; and the two ranges are kept for documentation, so that a policy rendered with them reaches neither the control plane nor the cluster's API.

## What it assumes

What the chart passes to the program, and whether `main` has it:

| The chart passes | Built |
|---|---|
| `pool run` | no |
| `--organisation <id>`, `--pool <id>` | no |
| `--identity-token <file>`, the token that the cluster issues, which the program reads again as the cluster renews it | no |
| `--pool-token <file>` | no |
| `--order-key <file>`, in whatever form the program comes to read | no |
| the variable `FIRSTORDER_URL`, the control plane's address | in part: the program's client reads it, for the card commands, and takes an address of plain HTTP alone, where this chart gives one of TLS |

The control plane does its part of none of this yet either: it answers no call of a pool, knows no pool's identity, and signs no work order.

What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept, and the network policy to the pod that it selects. That a pod starts, and that a policy binds, are proved only by a cluster: a cluster that enforces no network policy ignores it, and a pod may start before its policy is in force.

## What it does not render

The chart makes no Secret, and names its image by its digest. Beside what [it cannot do yet](#what-it-cannot-do-yet), it says nothing of which nodes the pool's runner is placed on.
