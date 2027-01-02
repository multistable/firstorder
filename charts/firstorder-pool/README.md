# The chart of a pool

This Helm chart is for the cluster in which an organisation's sessions run. A [pool](../../docs/spec/flow.md#language) is where turns run, here one namespace of a cluster, and its runner takes each attempt from the control plane and starts it there: [the decision record of the two planes](../../docs/decisions/2026-12-23-two-planes-and-work-pulled-by-a-pool.md) says why work is pulled so. What this chart sets is set in the cluster, and nothing that the control plane says changes it.

firstorder is not ready for use, and no release of this chart is published: what is published is [the chart of each merge](#the-published-chart). The chart holds the pool's runner, the namespace of its sessions and [the rule of what may run there](#what-a-sessions-job-may-be): [what it cannot do yet](#what-it-cannot-do-yet) comes first.

With your own values in `pool.yaml`, this prints, from a checkout of the repository, what the chart renders:

```sh
helm template pool charts/firstorder-pool --values pool.yaml
```

For [the published chart](#the-published-chart), the file that `helm pull` wrote stands in place of the folder, so that what is rendered, or installed, is what was checked.

## What it cannot do yet

- **No check of the repository has run it in a cluster.** The checks run `pool run` over a cluster in memory. That it finds the cluster that its pod is in, believes that one's certificate, and can read each file that is mounted for it, only a cluster shows.
- **It takes no token that the cluster issues.** The program refuses `--identity-token` for now, so with `identity` as `values.yaml` has it the pool's runner ends as it starts. A pool that is to run gives [`identity.token`](#how-it-proves-whose-pool-it-is-of), a pool token.
- **It brings no agent.** A kind of session that is given no image runs the program's, as a scripted turn, which asks no model, and no image of an agent is published.
- **It has refused no Job yet.** The rule by which the cluster refuses a session's Job that is not [what this chart says](#what-a-sessions-job-may-be) is rendered, and no check of the repository starts a cluster to judge by it: [a trial on one](#a-trial-on-a-cluster) is what shows that it works.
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

One Deployment, **the pool's runner**, `pool run`, with a service account of its own. A pool has one active runner, so one runs, and no value changes that. It listens on nothing, and has no Service, no port and no probe, so a pod of it counts as available only once it has run for 60 seconds. A node that is drained or lost takes the pool's runner with it, until the cluster places it again.

**A roll-out ends the old runner first, and starts the new one once the old one is gone.** The old one finishes the round that it is in, in which it may still claim once and start what it is handed, tells the control plane that it retires, and claims nothing more: the chart gives it 390 seconds for that, more than it takes at its longest. What runs goes on meanwhile, and what is offered waits. Where the new one does not come up, as where its image, its Secret or its ConfigMap is not there, or where it ends as it starts, nothing of the pool is started until it does, or until the release is rolled back; `card why` then says of a card that waits for the pool that the place where agents run is offline.

**A pool is installed once.** A runner that registers takes the place of the one that is active, which then ends and which its cluster starts again: so two releases for one pool, in one cluster or in two, take each other's place for as long as both stand. Nothing in the chart, and nothing in the cluster, keeps a second one out: give each release a pool of its own.

Its pod asks for the share of the processor and the memory that `runner.resources` gives, and memory asked for is memory's limit, so that no request is above its limit, and a pod is stopped past it; no limit is put on the processor. It runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with no capability and the runtime's default system calls; and, which the profile does not ask for, with a root that it cannot write. It runs on any node that lets it, or, where a cluster keeps nodes apart, on those that `runner.tolerations` and `runner.nodeSelector` name.

**It mounts the token of the cluster's API,** since a pool's runner is what makes a Job for each attempt. With it the pool's runner does what [its Role](#what-the-pools-runner-may-do) says, in the sessions' namespace, and elsewhere what the cluster lets every service account do, and no more.

**The names are fixed.** The objects of a release are named after it, as `<release>-runner`, and no value changes that, but for the sessions' namespace, which `sessions.namespace` names. The token that the cluster issues to a service account names it by its namespace and its name, so whoever says which token is the pool's names this one. A release is one pool.

## The sessions' namespace

The chart makes the namespace that `sessions.namespace` names, in which each attempt of a session runs as a Job, and puts nothing in it that runs. It is never the release's own: helm refuses to render the chart where the two are one, since the runner's rights and what a Job may mount would then share a namespace with the Secret that may prove the pool. The chart always makes it, so an install is refused where a namespace of that name exists, and whoever installs the chart needs the right to make one. A cluster with two pools gives each a name of its own.

**Removing the release removes the namespace, with every session that runs there,** and so does an upgrade that gives `sessions.namespace` another name: the chart makes the new one, and helm removes the old. Left to itself, helm would then remove the namespace's network policy too, and wait for no pod, so that a session's pod would run on under no policy until it stopped. So that policy, and no other object of the chart, carries the annotation `helm.sh/resource-policy: keep`: helm leaves it, and the namespace's own removal takes it. The order in which a cluster empties a namespace, and so whether a pod there is gone before its policy, is the cluster's own. No cluster was started to show any of this.

- **What a pod there may be.** The namespace carries the label by which the cluster refuses a pod that is not under the `restricted` profile of its pod standards, as version 1.33 has it: none that is privileged, runs as root, mounts a path of its node or shares its node's network. Here the cluster refuses the pod and not the Job, which then waits for a pod that never comes; [the rule of admission](#what-a-sessions-job-may-be) refuses the Job itself, and for more than the profile does.
- **Its service accounts.** One for each kind of session, `<release>-build` and `<release>-investigate`, so that a cloud role can be given to one kind and not to the other. The chart gives neither a right in the cluster, and neither mounts a token of the cluster's API into a pod that does not ask for one; a Job whose pod asks is refused. The cluster itself makes a third in every namespace, `default`, which is not the chart's, to which nothing here gives a right, and as which no Job runs.

### What it holds at once

A quota, `sessions.quota`, is the most that the namespace holds at once. The numbers of `values.yaml`:

| Value | What it counts | In `values.yaml` | At the quota |
|---|---|---|---|
| `jobs` | every Job that is there, one that ended among them, until it is removed | 20 | the cluster refuses the next Job, so the pool's runner is told at once |
| `pods` | the pods that have not ended | 2 | the cluster refuses the next pod |
| `cpu` | what those pods ask for of the processor together, and what their limits come to, each held to this | `4` | the cluster refuses the next pod |
| `memory` | what those pods ask for of memory together, and what their limits come to, each held to this | `8Gi` | the cluster refuses the next pod |

**A pod that is refused is not lost.** Its Job is there and has no pod, and the cluster tries again, less and less often, until there is room or the Job's own time is up. Nothing that runs is stopped by the quota, and a quota that is lowered stops nothing. **A pod with a container that gives no limit of the processor, or none of memory, is refused,** since the quota could not count it; one that gives a limit and does not say what it asks for asks for its limit. The quota does not count the room that a pod takes on its node's disk, nor the Secrets that are there. **Each container of a session's Job is given its kind's whole share,** so that a Job of two containers counts for two: a quota has room for as many sessions as shares of `sessions.kinds` fit in it, which is two in `values.yaml`.

## What a session's Job may be

The cluster itself refuses, in the sessions' namespace, a Job that is not what this chart says, so that a pool's runner that was taken over, or that has a fault, starts nothing else there. [The security architecture](../../docs/security/architecture.md#the-sandbox-and-what-a-pool-says-of-itself) calls it admission. It is three objects of Kubernetes' own kind `ValidatingAdmissionPolicy`, which a cluster has from version 1.30 on, each with the binding that puts it in force: no webhook, and nothing of the program's, answers for it. A refusal is the cluster's answer to the call that would have made the object, and says what was refused and how to mend it.

- **A Job** is made by the service account of the pool's runner and by nobody else, and holds [what the table says](#what-its-job-carries).
- **A pod** is made by the cluster's own controller of Jobs, `system:serviceaccount:kube-system:job-controller`, and by nobody else. It is told by who asks, and never by the pod's owner, a field that whoever makes a pod sets.
- **A Secret** is of any type but `kubernetes.io/service-account-token`, whoever makes it: the cluster fills one of that type with a token of a service account, which does not end. Nor does it have a finalizer, by which it would stay once it is removed.

The three are named `<release>-jobs.<the sessions' namespace>`, `<release>-pods.<…>` and `<release>-secrets.<…>`, since they belong to the whole cluster and not to a namespace; and each binds in that one namespace alone, so that two pools of a cluster never meet.

**A first install, an upgrade from a chart with no rule, and one that gives `sessions.namespace` another name each give the pool's runner its rights before the rule stands,** since helm makes these objects after all others, and the pool's runner claims as soon as it runs. No pod of it starts while the ConfigMap that `orderKey` names is not there: so whoever installs a pool for sessions that are not their own names one there that does not exist yet, and makes it only once the three policies and their bindings are there. An install that fails at one of them, as where whoever installs may not make one, leaves the runner with no rule too. Helm removes them after all others too.

### What its Job carries

What the pool's runner writes in the Job of an attempt, of [the one file](#the-file-that-its-job-is-made-of) that the chart gives it. The table is where this is stated, and a test of the runner makes the Job of that file, as the chart renders it, and holds it to each line of the rule beside it, and to [`ci/admission/job.yaml`](ci/admission/job.yaml) of the repository, which is such a Job, whole.

| Field | What it holds |
|---|---|
| the Job's name | `fo-` and 32 hexadecimal digits in lower case, 35 characters in all: one name for each attempt, which the Secret that is made for the attempt has too. A Secret that exists for a kind of session has no name of that form, and the chart takes none |
| `serviceAccountName` of its pod | `<release>-build` or `<release>-investigate`, which says of which kind the session is, for each line below |
| `automountServiceAccountToken` of its pod | `false`, written out: the rule reads one that is left out as true, whatever the service account says |
| `image` of each container | the kind's own, as `<repository>@<digest>`; or, where the kind is given none, the program's, which the pool's runner runs too |
| `args` of the session's container | none for an image of the kind's own, which so runs the command that it was built with; and for the program's, `scripted-turn`, by which it runs a scripted turn, which asks no model. The rule does not judge it |
| `volumes` | scratch space, `emptyDir`, and Secrets, and nothing else: no path of the node, no projected token, no disk |
| `sizeLimit` of each `emptyDir` | more than 0, and the kind's `scratch` at the most |
| each Secret that a volume, `env` or `envFrom` names | the attempt's own, by the Job's name, or one of the kind's `secrets` |
| `resources.limits` of each container | `cpu`, `memory` and `ephemeral-storage`, which are the kind's `cpu`, `memory` and `scratch`, and no other |
| `resources.requests` of each container | nothing, or for each the same as its limit |
| `readOnlyRootFilesystem` of each container | `true`; but for a kind whose `writableRoot` is true, `false`, and there the rule takes either |
| `tolerations`, `nodeSelector` and `runtimeClassName` of its pod | those of `sessions`, the same and in the same order; left out where the chart gives none |
| `restartPolicy` | `Never` for the pod, and none for a container, but for a side container, which is one of the `initContainers` and has `Always`; and no `restartPolicyRules` |
| `backoffLimit`, `parallelism`, `completions` | 0, and 1 and 1, which are what the last two are when they are left out: an attempt is one pod. A `podFailurePolicy` ignores no failure |
| `activeDeadlineSeconds` of the Job, and of its pod | 14400 at the most, each: the longest turn, [240 minutes](../../docs/spec/flow.md#language). The pod has one of its own since a Job that is removed no longer ends its pod |
| `suspend` and `managedBy` of the Job; `finalizers` of the Job, and of its pod | left out: no deadline ends a Job that is suspended or that another controller keeps, and what has a finalizer stays once it is removed, until something takes that off |
| `terminationGracePeriodSeconds` of its pod | 180 at the most: the grace of a stop, in which a turn that is told to stop ends in order |
| annotations of the Job and of its pod | those of `sessions.annotations` that it needs, each with the value there, and no other |
| what it never has | a container that is privileged or is given a capability; the node's network, processes or IPC; a probe or a lifecycle hook, which can name a host that the node then asks, past the sessions' network policy; `imagePullSecrets`; `nodeName` or an affinity; a priority class; a device, by `resourceClaims`; `resources` of the pod as a whole |

Its pod is under [the namespace's pod standards](#the-sessions-namespace) too, which ask each container to run as a user that is not root, to gain no privilege, to drop every capability and to keep the runtime's default system calls. A Job that lacks one of these is let in, and its pod is not.

**The Job names no user and no group, and the rule asks for neither:** the image's own user holds, whatever its number is. An image that says root, a name or nothing is let in, and its node never begins it, so that its attempt waits for its deadline: an image of one's own says a number that is not 0.

In its pod, a session finds its work order and its first token under `/run/order`. The variable `FIRSTORDER_TOKEN_FILE` names `/work/token`, where each command of `firstorder` looks for the token, and which is not there as the session begins: the program's own image writes its first token there as it starts, and each that it is given after. An image of one's own does the same before it runs such a command. It finds each Secret of its kind under `/run/secrets/<name>`, each key as a file, and may write under `/work` alone, which a cluster makes open to every user of the pod. **A kind whose `writableRoot` is true may write the rest of its container too,** wherever the image lets its user, until the session ends. That loosens what keeps an agent in, for that kind alone, so it is for an image that cannot work without it.

**An annotation is listed because it is how a tool of a cluster is told to do something to a pod.** One that a pool may well want is `cluster-autoscaler.kubernetes.io/safe-to-evict: "false"`, which asks a cluster's autoscaler not to move a session while it works.

### The file that its Job is made of

What the Job of every session is made of is one file, the key `sessions.json` of the ConfigMap `<release>-sessions`, in the release's own namespace, of the shape that [`contracts/pool-sessions.json`](../../contracts/pool-sessions.json) states. The rule is rendered of the same values, so that neither asks for what the other does not say. The file names each Secret of a kind, and holds nothing of what is in one. The longest turn and the grace of a stop are not in it, since they are no values: the program and the rule each state them, and a test holds the two together. The pod of the pool's runner mounts the file, and the program reads it once, as it starts.

**The program refuses a file that holds a field that it does not know,** and says which, and passes over none: a runner that did would make Jobs that the rule refuses. So a version of the chart runs with the image that it names, and not with an older one.

**The pod of the pool's runner carries the file's sha256, as the annotation `checksum/sessions`,** so that an upgrade that changes a session's values alone starts the pool's runner again: a cluster starts nothing again for a changed ConfigMap. **Until such an upgrade has ended the old runner, which may take the 390 seconds that it is given, the file that it read and the rule may be of two versions,** since helm writes the rule after the Deployment and does not wait for the old runner: in the round that it ends with, it may meet the new rule. And for some seconds the new runner may meet the old one. A start that the rule then refuses is handed back as never started and counts against its turn, and the fourth loss that counts [ends the turn](../../docs/spec/flow.md#laws). The rule lets in the Job of a kind whose values did not change, and one that the old runner makes of a kind that may now write its root.

### What the rule leaves open

- **It judges an object as it is made, and no change to one after,** since the cluster's own controllers write to a Job and to a pod as they run: a Job whose image the chart has since replaced could then not be removed. The pool's runner has no right to change either.
- **It judges who makes a pod, and not what the pod is,** since a cluster's own webhooks add to pods, as the one that hands a pod its cloud role does. So what such a webhook puts in a session's pod, a token or a container, is not refused here.
- **It does not judge a field that it does not name.** The commands, the variables and the labels of a Job are free. So is a field that a version of Kubernetes later than this rule adds, until the rule names it.
- **It takes the values as they are given.** Two kinds of session that are given one Secret may both name it, as both may need one key of the model, and nothing asks whether that was meant.

### What it asks of a cluster

- Whoever installs the chart may make a `ValidatingAdmissionPolicy` and its binding, which is a right over the whole cluster.
- The cluster runs each of its controllers under a service account of its own, as the flag `--use-service-account-credentials` of its controller manager has it. Where they share one identity, the rule refuses each pod, and no session runs. A hosted cluster does not show the flag, and what each provider sets was not found out: the last step of [the trial](#a-trial-on-a-cluster), a Job that is kept and whether it has a pod, is what shows it.
- The sessions' images are pulled by the node's own right to do so. For a private registry that asks for a Secret, the cluster's administrator puts that Secret in the sessions' namespace and names it in the service account of the kind; the chart does neither, and has no value for it.
- A tool that writes into every Job of the cluster, an annotation, a toleration, a priority class or a container, leaves the sessions' namespace out, or no Job is let in there.
- Each session is held to its share of the processor, even where the node has room, since its request is its limit.

### A trial on a cluster

**No check here has a cluster evaluate an expression:** the checks hold the three policies to the schema of their kind, which takes any text for one, and a test of the runner judges by each of them what it is for, the Job and the Secret that the runner makes and the pod of the trial, with a reader of that language that is not the cluster's own. An expression that a cluster cannot compile is refused with the policy that holds it, as that is made: the install fails, and what it made stays, which the first time is the pool's runner, its rights and the sessions' namespace, without that policy's rule. That is the open side, and so is an install by somebody who may not make a policy: remove such a release. `helm install --rollback-on-failure` removes one itself, and also waits until what it made is ready, which the pool's runner is once it has run for 60 seconds, and never where its image, its Secret or its ConfigMap is not there, as with the values of the trial below. An expression that the cluster finds too costly, or that fails as it is judged, refuses every Job, since each policy refuses what it cannot judge: the safe side, and a pool that runs nothing. Only a cluster shows that neither is so, and that each refusal is the one that was meant. [`ci/admission/`](ci/admission/) of the repository holds what a trial needs, for a cluster that is kept for trials: the Job that is let in, one patch of it for each thing that is refused, and a pod and two Secrets that are. Each file of a refusal gives the sentence that is to come back, and a test holds each to a message of the rule.

```sh
helm install firstorder-pool charts/firstorder-pool --namespace firstorder-pool --create-namespace \
  --values charts/firstorder-pool/ci/values/example.yaml
cd charts/firstorder-pool/ci/admission
runner=system:serviceaccount:firstorder-pool:firstorder-pool-runner
kubectl create --dry-run=server --as "$runner" --filename job.yaml   # is let in
for trial in refused/*.yaml; do
  grep '^# The cluster says:' "$trial"
  kubectl patch --local --filename job.yaml --patch-file "$trial" --output yaml | kubectl create --dry-run=server --as "$runner" --filename -
done
kubectl create --dry-run=server --filename job.yaml --filename pod.yaml --filename secret.yaml \
  --filename secret-with-a-finalizer.yaml   # four refusals, the first since you are not the pool's runner
```

With `--dry-run=server` the cluster judges each object and keeps none; whoever runs it needs the right to act as that service account. `kubectl get validatingadmissionpolicies --output yaml` prints, under `status.typeChecking`, the warnings of a second look, in which the cluster holds each expression to the fields of a Job: it changes nothing of what is refused, and an empty one says that nothing was found.

No dry run shows that the cluster's controller of Jobs may make a pod, since a Job that is not kept has none. For that, make a runtime class of the name `sandbox-example`, and then the Job, without `--dry-run`: its pod is there, and waits for a node. Where the rule refuses the pod, an event of the Job says so, with the rule's own words.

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

**What one that was taken over could do** is what those verbs allow and [the rule of admission](#what-a-sessions-job-may-be) lets in. A Role knows no owner, so it allows them over every Job there, whoever made it: such a runner could read what every Job says, remove each, and fill the quota. And it could start Jobs of its own: any command, in a kind's image, as that kind's service account. Such a Job reads each Secret that the kind may name, and that of an attempt whose Job's name it takes, holds the kind's cloud role, sends what it reads to any address that a session reaches at port 443, and does so for as long as the longest turn. So a kind is given no Secret and no cloud role that it can do without.

What it could not do is start a Job that runs another image, names any other Secret, holds a token of the cluster's API or runs as another service account; nor make a pod itself. Of what it did, this would outlive it: a Job, until its deadline; a pod whose Job it removed and left there, until the pod's own deadline, or, where the pod never started, until somebody removes it, since that deadline is counted from the start; and a Secret that it made and that names no Job as its owner, which nothing removes. The rule judges neither the removal of a Job nor what a Secret holds.

## How it proves whose pool it is of

`identity` takes one of two forms, and never both:

- **`workload: {}`**, a token that the cluster issues to the service account of the pool's runner. It lasts an hour, the cluster renews it, and its audience is `firstorder:<organisation>/pool/<pool>`, so that it proves this one pool and nothing else. The control plane checks it against the keys that the cluster's issuer publishes, so it must be told of that issuer, as `front.poolIssuers` of [the cell's chart](../firstorder/README.md#who-vouches-for-a-pool) does, and be able to reach it. Nothing secret is given to the pool.
- **`token`**, a pool token, from one key of a Secret that exists, for a cluster whose issuer the control plane is not told of, or cannot reach. Since a file of values is laid over `values.yaml`, whose form is `workload`, a file of values that takes `token` also sets `workload` to null, as [`ci/values/example.yaml`](ci/values/example.yaml) of the repository does.

The key that the pool's runner checks each work order's signature against, `orderKey`, comes from a ConfigMap that exists: it is the public half of the key that the control plane's engine signs with, in PEM, as `openssl pkey -in order-signing-key.pem -pubout` writes it, and the pool's runner does not start with another. The deployment puts it there, and the control plane never hands it out, so that a front that was taken over cannot change which orders the pool takes.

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

`values.schema.json` refuses any other key, and [`ci/refused/`](ci/refused/) of the repository keeps values that it refuses. Whoever deploys the pool sets each value but `image.digest`.

| Value | What it is | In `values.yaml` |
|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. The packaging sets it, in [the published chart](#the-published-chart). | the image that the same merge built, in the published chart; in the tree, 64 zeros, which name no image |
| `controlPlane` | The control plane's address, `https://<host>[:<port>]`, over TLS alone. | a host in `.invalid` |
| `organisation` | The id of the organisation whose pool it is. | `example` |
| `pool` | The pool's id. | `example` |
| `identity` | `workload: {}`, or `token`, with its Secret's `secret` and `key`: one of the two. | `workload: {}` |
| `orderKey` | The ConfigMap, `configMap`, and its key, `key`, that hold the key that work orders are checked against, a public one in PEM. | `firstorder-order-key`, `order-key` |
| `runner.resources` | What the pod of the pool's runner asks for: `cpu` and `memory`, as Kubernetes writes them. | `100m`, `256Mi` |
| `runner.tolerations`, `runner.nodeSelector` | The nodes that the pod of the pool's runner runs on: the taints that it tolerates, each a `key` with its `operator`, `value` and `effect`; and the labels that its node carries. | none, and so any node with no taint |
| `sessions.namespace` | The name of the namespace that the chart makes for the pool's sessions: not the release's own. An upgrade under another name removes the old one, with every session there. | `firstorder-sessions` |
| `sessions.quota` | What that namespace holds at once: `jobs`, `pods`, `cpu` and `memory`, [as above](#what-it-holds-at-once). | 20, 2, `4`, `8Gi` |
| `sessions.outside` | The ranges that a session reaches at port 443, each a `cidr` and what it leaves out, `except`, one at least. One that holds `169.254.169.254` leaves it out. | every address but the private, the shared and the link's |
| `sessions.tolerations`, `sessions.nodeSelector` | The nodes that a session runs on, in the same form. [Its Job](#what-its-job-carries) has these and no other. | none, and so any node with no taint |
| `sessions.runtimeClassName` | The runtime class of a session's pod, which exists in the cluster. | none, and so the cluster's own |
| `sessions.annotations` | The annotations that a session's Job and its pod may carry, each with its value. | none |
| `sessions.kinds` | What each kind of session is given, `build` and `investigate`: its `resources`, `cpu`, `memory` and `scratch`; the `secrets` that its Job may name beside its attempt's own, each once, by their names in the sessions' namespace; where it runs another image than the program's, its own `image`, as `repository` and `digest`, whose own command then runs; and `writableRoot`, whether it [may write the root of its container](#what-its-job-carries). | `2`, `4Gi` and `10Gi`; no Secret; no image, and so the program's, as a scripted turn; and `false`, for each |
| `network.resolver` | The labels of a namespace, `namespace`, and of its pods, `pods`, which the pool's runner and each session ask. | the cluster's own resolver |
| `network.controlPlane` | The ranges of the control plane's addresses, each a `cidr` and what it leaves out, `except`, one at least, reached at the port of `controlPlane`. The policy names addresses and never hosts, so the pool's runner reaches whatever answers in these ranges at that port; where they are every public address at 443, the forge and the model's API are among them. | a range kept for documentation |
| `network.clusterApi` | The ranges of the addresses of the cluster's API, `ranges`, one at least, and its port, `port`. | a range kept for documentation, and 443 |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. In [the published chart](#the-published-chart) the packaging has written over it the digest of the image that the same merge built, and the merge's version over `version` in `Chart.yaml`; neither is written in the tree. Likewise the control plane's host ends in `.invalid`, which never resolves; no ConfigMap of the name that `values.yaml` gives exists until a deployment makes it; and the two ranges are kept for documentation, so that a policy rendered with them reaches neither the control plane nor the cluster's API.

## What it assumes

What the chart passes to the program, and whether the program of the same commit takes it:

| The chart passes | Built |
|---|---|
| `pool run` | yes |
| `--organisation <id>`, `--pool <id>` | yes |
| `--namespace <name>`, the sessions' namespace | yes |
| `--identity-token <file>`, the token that the cluster issues | no: the program refuses the flag, and the pool's runner ends as it starts |
| `--pool-token <file>` | yes: it reads the file again before each call, so a token that is written over the other in its Secret is used once the cluster has written it into the pod |
| `--order-key <file>`, the public half of the engine's key, in PEM | yes |
| `--sessions <file>`, [what a session's Job is made of](#the-file-that-its-job-is-made-of) | yes |
| the variable `FIRSTORDER_URL`, the control plane's address | yes: it takes an address of TLS, as this chart gives one, and checks the server's certificate against the image's own authorities |

Of the control plane's side a part is built: it makes an organisation's pools, each with a pool token: the first for its admin, by their laptop or signed in from a browser, and any other for a person who is signed in from a browser; and it answers a pool's calls, by its pool token, or, for a pool that is kept with an issuer and a subject, by a token that this issuer signs, as laws 58, 46 and 127 of [`flow.md`](../../docs/spec/flow.md#laws) say. No command asks for a pool yet, and the control plane keeps none with an issuer yet. Its engine signs each work order, as law 67 there says, and the pool's runner starts none that this key did not sign, as law 69 says.

What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept, and each network policy to the pods that it selects. That a pod starts, and that a network policy, a quota, a Role or [the rule of admission](#a-trial-on-a-cluster) binds, are proved only by a cluster: a cluster that enforces no network policy ignores it, and a pod may start before its policy is in force.

## What it does not render

The chart makes no Secret, and names its image by its digest. Beside what [it cannot do yet](#what-it-cannot-do-yet), it keeps the pool's runner and a session on no nodes of their own unless `runner.nodeSelector` and `sessions.nodeSelector` do, so the two may share one.
