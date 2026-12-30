# The chart of a pool

This Helm chart is for the cluster in which an organisation's sessions run. A [pool](../../docs/spec/flow.md#language) is where turns run, here one namespace of a cluster, and its runner is to take each attempt from the control plane and start it there: [the decision record of the two planes](../../docs/decisions/2026-12-23-two-planes-and-work-pulled-by-a-pool.md) says why work is pulled so. What this chart sets is set in the cluster, and nothing that the control plane says changes it.

firstorder is not ready for use, and no release of this chart is published: what is published is [the chart of each merge](#the-published-chart). The chart is written ahead of the program, and holds the pool's runner and the namespace of its sessions: [what it cannot do yet](#what-it-cannot-do-yet) comes first.

With your own values in `pool.yaml`, this prints, from a checkout of the repository, what the chart renders:

```sh
helm template pool charts/firstorder-pool --values pool.yaml
```

For [the published chart](#the-published-chart), the file that `helm pull` wrote stands in place of the folder, so that what is rendered, or installed, is what was checked.

## What it cannot do yet

- **It runs no session.** The program has no command `pool run`: [the runner of a pool](../../crates/cli/runner/AGENTS.md) is code that nothing runs yet, and none of it starts an attempt in a cluster. So the Deployment that the chart renders does not start one.
- **It says nothing of what a session's pod is.** Which image a kind of session runs, what it asks for and which Secrets it is given are no values of the chart, since nothing would read them.
- **It refuses no Job for what it holds.** The rule by which the cluster refuses a session's Job that is not what the pool's runner makes, [admission](../../docs/security/architecture.md#the-sandbox-and-what-a-pool-says-of-itself), is still to come. Until it is rendered, whoever acts as the pool's runner can start, in the sessions' namespace, a Job of any image, that mounts any Secret there and runs as any service account there: [the runner's rights](#what-the-pools-runner-may-do) say what bounds it.
- **It gives a pool no egress,** its one way out, which [the security architecture](../../docs/security/architecture.md#the-egress-one-way-out) designs and no build has. Until a pool has one, a session's pod holds a forge token and the model's key, which whatever runs in the pod can use, and can reach any outside address at port 443: a network policy of Kubernetes' own names addresses and never hosts, so it holds no session to a list of hosts.
- **It adds no authority of one's own.** The program checks the control plane's certificate against the image's own authorities, and no value of the chart names another, so a control plane whose certificate an authority of one's own signed is not believed.

## The published chart

Each merge to `main` publishes this chart at `oci://ghcr.io/multistable/charts/firstorder-pool`, under [the merge's version](../../packaging/README.md#the-image-of-each-merge), such as `0.1.0-alpha.1.17`. It is the chart of that commit, and its `values.yaml` names by its digest the image that the same merge built, so that one version of the chart names one build of the program. Every such version is a pre-release: helm takes one that is asked for by name, or by a range that admits pre-releases, as `>=0.1.0-0` does.

A tag can be pushed over, and a digest cannot. `helm pull` prints the digest of the chart that it fetched, and the attestation of that digest names the workflow that published it, `refs/heads/main` and the commit:

```sh
helm pull oci://ghcr.io/multistable/charts/firstorder-pool --version <version>   # writes firstorder-pool-<its version>.tgz, and prints the digest
gh attestation verify oci://ghcr.io/multistable/charts/firstorder-pool@<digest> --repo multistable/firstorder \
  --signer-workflow multistable/firstorder/.github/workflows/image.yml \
  --source-ref refs/heads/main --source-digest <commit>
```

The certificate of the attestation names the commit, and the same command prints it with `--format json` in place of `--source-digest <commit>`, a flag for whoever knows the commit already.

`helm show values firstorder-pool-<its version>.tgz`, of the file that `helm pull` wrote, prints the image's digest, and [an image is checked](../../packaging/README.md#the-image-of-each-merge) the same way.

## What it runs

Two things: the pool's runner, in the release's own namespace, and an empty namespace for its sessions, [below](#the-sessions-namespace).

One Deployment, **the pool's runner**, `pool run`, with a service account of its own. A pool has one active runner, so one runs, and no value changes that; a roll-out starts the new one before it stops the old one. It listens on nothing, and has no Service, no port and no probe, so a roll-out counts a new one as available only once it has run for 60 seconds, and one that ends as it starts replaces none. A node that is drained or lost takes the pool's runner with it, until the cluster places it again.

Its pod asks for the share of the processor and the memory that `runner.resources` gives, and memory asked for is memory's limit, so that no request is above its limit, and a pod is stopped past it; no limit is put on the processor. It runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with no capability and the runtime's default system calls; and, which the profile does not ask for, with a root that it cannot write.

**It mounts the token of the cluster's API,** since a pool's runner is what makes a Job for each attempt. With it the pool's runner does what [its Role](#what-the-pools-runner-may-do) says, in the sessions' namespace, and elsewhere what the cluster lets every service account do, and no more.

**The names are fixed.** The objects of a release are named after it, as `<release>-runner`, and no value changes that, but for the sessions' namespace, which `sessions.namespace` names. The token that the cluster issues to a service account names it by its namespace and its name, so whoever says which token is the pool's names this one. A release is one pool.

## The sessions' namespace

The chart makes the namespace that `sessions.namespace` names, in which each attempt of a session is to run as a Job, and puts nothing in it that runs. It is never the release's own: helm refuses to render the chart where the two are one, since the runner's rights and what a Job may mount would then share a namespace with the Secret that may prove the pool. The chart always makes it, so an install is refused where a namespace of that name exists, and whoever installs the chart needs the right to make one. A cluster with two pools gives each a name of its own.

**Removing the release removes the namespace, with every session that runs there,** and so does an upgrade that gives `sessions.namespace` another name: the chart makes the new one, and helm removes the old. Left to itself, helm would then remove the namespace's network policy too, and wait for no pod, so that a session's pod would run on under no policy until it stopped. So that policy, and no other object of the chart, carries the annotation `helm.sh/resource-policy: keep`: helm leaves it, and the namespace's own removal takes it. The order in which a cluster empties a namespace, and so whether a pod there is gone before its policy, is the cluster's own. No cluster was started to show any of this.

- **What a pod there may be.** The namespace carries the label by which the cluster refuses a pod that is not under the `restricted` profile of its pod standards, as version 1.33 has it: none that is privileged, runs as root, mounts a path of its node or shares its node's network. The cluster refuses the pod and not the Job, which then waits for a pod that never comes.
- **Its service accounts.** One for each kind of session, `<release>-build` and `<release>-investigate`, so that a cloud role can be given to one kind and not to the other. The chart gives neither a right in the cluster, and neither mounts a token of the cluster's API into a pod that does not ask for one. The cluster itself makes a third in every namespace, `default`, which is not the chart's, and to which nothing here gives a right.

### What it holds at once

A quota, `sessions.quota`, is the most that the namespace holds at once. The numbers of `values.yaml`:

| Value | What it counts | In `values.yaml` | At the quota |
|---|---|---|---|
| `jobs` | every Job that is there, one that ended among them, until it is removed | 20 | the cluster refuses the next Job, so the pool's runner is told at once |
| `pods` | the pods that have not ended | 2 | the cluster refuses the next pod |
| `cpu` | what those pods ask for of the processor together, and what their limits come to, each held to this | `4` | the cluster refuses the next pod |
| `memory` | what those pods ask for of memory together, and what their limits come to, each held to this | `8Gi` | the cluster refuses the next pod |

**A pod that is refused is not lost.** Its Job is there and has no pod, and the cluster tries again, less and less often, until there is room or the Job's own time is up. Nothing that runs is stopped by the quota, and a quota that is lowered stops nothing. **A pod with a container that gives no limit of the processor, or none of memory, is refused,** since the quota could not count it; one that gives a limit and does not say what it asks for asks for its limit. The quota does not count the room that a pod takes on its node's disk, nor the Secrets that are there.

## What the pool's runner may do

A Role, `<release>-runner`, in the sessions' namespace and no other, is bound to the service account of the pool's runner. It holds these verbs, written out, and no wildcard:

| Over | Verb | Why |
|---|---|---|
| Jobs | `create` | to start an attempt |
| | `list` | to say which attempts the pool holds, once it starts again and while it runs |
| | `get` | to ask after one attempt by its name, as when the answer to a `create` or a `delete` was lost; it reads no more than `list` shows |
| | `delete` | to stop an attempt, and to remove one that ended, which the quota counts until then |
| Pods | `list` | to say how an attempt ended, by its exit code and by the cluster's reason, such as memory past its limit, which a Job does not say |
| Secrets | `create` | to hand an attempt its work order and its token, in a Secret that names the attempt's Job as its owner, so that the cluster removes it once the Job is gone |

**What it is not given,** since it needs none of it: to change a Job, a pod or a Secret that is there; to make or remove a pod itself; to read a pod's log, or run a command in one; to read, list or remove a Secret; to watch, since it asks again; any right over the namespace, its quota, its network policy, its service accounts or its Role; and any right in its own namespace, or over the cluster.

**What one that was taken over could do** is what those verbs allow, and a Role knows no owner, so it allows them over every Job there, whoever made it. It could read what every Job there says, and remove each; fill the quota; and start a Job of its own. Reading no Secret by the cluster's API, it could still have a Job mount one, if it knows or guesses its name, and send out what it holds; and it could run a Job as either kind's service account, and so take the cloud role of either. The namespace's pod standards, its quota and its network policy hold such a Job as they hold any. Some of what it did would outlive it: a Job that it started with no deadline, which runs on; a pod whose Job it removed and left running, which no Job's deadline then ends; and a Secret that the cluster fills with a service account's token that does not expire, which holds no right that the chart gives. Nothing closes any of these today. Admission, as [this page](#what-it-cannot-do-yet) and [the security architecture](../../docs/security/architecture.md#the-sandbox-and-what-a-pool-says-of-itself) describe it, would judge a Job or a pod as it is made, and so narrow what such a runner can start. It would judge neither the removal of a Job nor the making of a Secret, and neither page says that it would ask a Job for a deadline.

## How it proves whose pool it is of

`identity` takes one of two forms, and never both:

- **`workload: {}`**, a token that the cluster issues to the service account of the pool's runner. It lasts an hour, the cluster renews it, and its audience is `firstorder:<organisation>/pool/<pool>`, so that it proves this one pool and nothing else. The control plane checks it against the keys that the cluster's issuer publishes, so it must be able to reach that issuer. Nothing secret is given to the pool.
- **`token`**, a pool token, from one key of a Secret that exists, for a cluster whose issuer the control plane cannot reach. Since a file of values is laid over `values.yaml`, whose form is `workload`, a file of values that takes `token` also sets `workload` to null, as [`ci/values/example.yaml`](ci/values/example.yaml) of the repository does.

The key that the pool's runner checks each work order's signature against, `orderKey`, comes from a ConfigMap that exists. The deployment puts it there, and the control plane never hands it out, so that a front that was taken over cannot change which orders the pool takes.

## Who reaches what

Two network policies, one for the pool's runner and one for every pod of the sessions' namespace. Each names both ways, so that nothing that it does not name reaches those pods, and they reach nothing that it does not name, but for one thing that no policy closes: a cluster always lets a pod and the node that it is on reach each other.

### The pool's runner

- **Nothing reaches the pool's runner.**
- **It reaches** the cluster's resolver of names, `network.resolver`, at port 53; the ranges of the control plane, `network.controlPlane`, at the port of the address `controlPlane`, 443 where it names none; and the ranges of the cluster's API, `network.clusterApi`, at its port. It reaches nothing else. Where those ranges are the control plane's own and the API's own, that leaves out the forge, the model, and the address by which a cloud hands a pod its role, since the pool's runner calls nothing of a cloud's.
- **The policy names addresses and never hosts,** so the pool's runner reaches whatever answers in the ranges of `network.controlPlane` at that port; where they are every public address at 443, the forge and the model's API are among them. A control plane with fixed addresses is given by them alone. One with none is given as every address but the private ranges, and then the pool's runner, which holds the token of the cluster's API and the one that proves the pool, can send either to any public address at that port.

The resolver is named by the labels of its namespace and of its pods, one of each at least, since a selector of none selects every namespace or every pod. A cluster that resolves names on each node, and not in pods, may answer none under this policy. The control plane and the cluster's API are named by ranges of IPv4 addresses. Some clusters judge a call to their API by the address and port of the API's Service, and others by those of the server behind it: `network.clusterApi` holds what the cluster judges by, and only a call from the cluster shows which it is.

The same is so of a control plane in the pool's own cluster, which is called at that cluster's way in: some clusters judge the call by the address and port of the way in's Service, and others by those of the pod behind it. `network.controlPlane` can hold either's addresses, but the policy opens the port of `controlPlane` alone. So where the cluster judges by the pod, such a pool works only where the two ports are one, or where the way in's Service also answers at its pods' port and `controlPlane` names that port.

### A session

The policy selects every pod of the sessions' namespace, by no label, so that a pod is under it whatever its labels say.

- **Nothing opens a connection to a session's pod:** no rule lets one in, from another session's pod, from the pool's runner or from anywhere else.
- **It may open a connection to** three things:
  - the cluster's resolver of names, `network.resolver`, at port 53;
  - the ranges of `sessions.outside`, at port 443. In `values.yaml` they are every IPv4 address but `10.0.0.0/8`, `172.16.0.0/12` and `192.168.0.0/16`, which are private, `100.64.0.0/10`, which is shared, and `169.254.0.0/16`, which is a link's;
  - `169.254.170.23`, at port 80: the one address at which EKS Pod Identity hands a pod the cloud role of its own service account. A service account that was given no role gets none there, and in a cluster of another kind nothing answers.
- **It may open none to anything else.** Not to **the node's metadata address, `169.254.169.254`,** which hands out the node's own cloud role: a range of `sessions.outside` that holds it, and does not leave it out by an `except`, is refused by the schema. Nor, with the ranges of `values.yaml`, to the pool's runner, to another session, to any other pod or Service of a cluster whose addresses are private, or to a private address beyond it. Nor to any address at another port, so none by SSH or plain HTTP; nor to an address of IPv6.

**What that leaves open.** The policy names addresses and never hosts, so a session reaches whatever answers at 443 in those ranges: every public address, as `values.yaml` has it. The cluster's own API is among them where it answers at a public address, and there a pod that mounts no token of it is nobody. A name that is looked up can carry data out by itself, whatever the ranges are. Where a cluster's pods or nodes have addresses outside the private ranges, `sessions.outside` must leave those out too. And a cluster with a policy of its own kind that names hosts may be given one beside this chart, which this repository does not write.

## The values

`values.schema.json` refuses any other key, and [`ci/refused/`](ci/refused/) of the repository keeps values that it refuses. Whoever deploys the pool sets each value but the image's digest.

| Value | What it is | In `values.yaml` |
|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. The packaging sets it, in [the published chart](#the-published-chart). | the image that the same merge built, in the published chart; in the tree, 64 zeros, which name no image |
| `controlPlane` | The control plane's address, `https://<host>[:<port>]`, over TLS alone. | a host in `.invalid` |
| `organisation` | The id of the organisation whose pool it is. | `example` |
| `pool` | The pool's id. | `example` |
| `identity` | `workload: {}`, or `token`, with its Secret's `secret` and `key`: one of the two. | `workload: {}` |
| `orderKey` | The ConfigMap, `configMap`, and its key, `key`, that hold the key that work orders are checked against. | `firstorder-order-key`, `order-key` |
| `runner.resources` | What the pod of the pool's runner asks for: `cpu` and `memory`, as Kubernetes writes them. | `100m`, `256Mi` |
| `sessions.namespace` | The name of the namespace that the chart makes for the pool's sessions: not the release's own. An upgrade under another name removes the old one, with every session there. | `firstorder-sessions` |
| `sessions.quota` | What that namespace holds at once: `jobs`, `pods`, `cpu` and `memory`, [as above](#what-it-holds-at-once). | 20, 2, `4`, `8Gi` |
| `sessions.outside` | The ranges that a session reaches at port 443, each a `cidr` and what it leaves out, `except`, one at least. One that holds `169.254.169.254` leaves it out. | every address but the private, the shared and the link's |
| `network.resolver` | The labels of a namespace, `namespace`, and of its pods, `pods`, which the pool's runner and each session ask. | the cluster's own resolver |
| `network.controlPlane` | The ranges of the control plane's addresses, each a `cidr` and what it leaves out, `except`, one at least, reached at the port of `controlPlane`. The policy names addresses and never hosts, so the pool's runner reaches whatever answers in these ranges at that port; where they are every public address at 443, the forge and the model's API are among them. | a range kept for documentation |
| `network.clusterApi` | The ranges of the addresses of the cluster's API, `ranges`, one at least, and its port, `port`. | a range kept for documentation, and 443 |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. In [the published chart](#the-published-chart) the packaging has written over it the digest of the image that the same merge built, and the merge's version over `version` in `Chart.yaml`; neither is written in the tree. Likewise the control plane's host ends in `.invalid`, which never resolves; no ConfigMap of the name that `values.yaml` gives exists until a deployment makes it; and the two ranges are kept for documentation, so that a policy rendered with them reaches neither the control plane nor the cluster's API.

## What it assumes

What the chart passes to the program, and whether the program of the same commit takes it:

| The chart passes | Built |
|---|---|
| `pool run` | no |
| `--organisation <id>`, `--pool <id>` | no |
| `--namespace <name>`, the sessions' namespace | no |
| `--identity-token <file>`, the token that the cluster issues, which the program reads again as the cluster renews it | no |
| `--pool-token <file>` | no |
| `--order-key <file>`, in whatever form the program comes to read | no |
| the variable `FIRSTORDER_URL`, the control plane's address | in part: the program's client reads it, for the card commands, `feed` and `policy show`, and takes an address of TLS, as this chart gives one, checking the server's certificate against the image's own authorities |

Of the control plane's side a part is built: it makes an organisation's first pool, with a pool token, and answers a pool's calls, by a pool token alone, as laws 58 and 46 of [`flow.md`](../../docs/spec/flow.md#laws) say. No command asks for a pool yet, and the control plane reads no token that a cluster issues. Its engine signs each work order, as law 67 there says, and the pool's runner can check one, as law 69 says; `pool run`, which is to give it the key, is not built.

What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept, and each network policy to the pods that it selects. That a pod starts, and that a policy, a quota or a Role binds, are proved only by a cluster: a cluster that enforces no network policy ignores it, and a pod may start before its policy is in force.

## What it does not render

The chart makes no Secret, and names its image by its digest. Beside what [it cannot do yet](#what-it-cannot-do-yet), it says nothing of which nodes the pool's runner or a session is placed on, so the two may share one.
