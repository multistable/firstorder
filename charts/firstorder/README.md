# The chart of a cell

This Helm chart runs a cell's control plane: the program serving, as its two parts, the front and the engine, which [the threat model](../../docs/security/threat-model.md) defines. firstorder is not ready for use, and no release of this chart is published. The chart is written ahead of the program: the commands that it runs are not all built yet, and [what it assumes](#what-it-assumes) says which.

```sh
helm template firstorder charts/firstorder --values cell.yaml
```

## What it runs

Two Deployments of one image, each with a service account of its own:

- **The front**, `serve --part front`, which answers requests. It listens on `front.port`, on every IPv4 address of its pod and on no IPv6 one, and its Service, of the same name and port, reaches it inside the cluster. `front.replicas` of it run.
- **The engine**, `serve --part engine`, which advances cards and acts outside. It listens on nothing, and has no Service and no port. Two of it run: one holds the engine's lease and acts, and the other waits to take it. Since no probe can ask it, a roll-out counts a new engine as available only once it has run for 60 seconds, longer than the 30 that the program waits for its database before it ends, and stops no engine before a new one is available.

Each pod runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with a root that it cannot write, no capability, the runtime's default system calls, and no token of the cluster's API.

**The names are fixed.** The objects of a release are named after it, as `<release>-front` and `<release>-engine`, and no value changes that. A role of the cloud is bound to a service account by its namespace and its name, so whoever gives each part its role names these two service accounts.

## The values

`values.schema.json` refuses any other key, and `ci/refused/` keeps what it refuses.

| Value | What it is | Who sets it | In `values.yaml` |
|---|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | whoever deploys from another registry | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. | whoever packages the chart for a release | 64 zeros, which name no image |
| `front.replicas` | How many fronts run: one at least. | whoever deploys | 2 |
| `front.port` | The port that the front listens on and that its Service names: 1024 or more, since the program runs with no capability. | whoever deploys | 7171 |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. Whoever packages the chart for a release writes over it, in `values.yaml`, the digest of the image that the same release built, and the release's version over `version` in `Chart.yaml`, so that one version of the chart names one build of the program. No step packages the chart yet, and neither is written in the tree.

## What it assumes

What the chart passes to the program, flag by flag, and whether `main` has it:

| The chart passes | Built |
|---|---|
| `serve` | yes |
| `--listen 0.0.0.0:<front.port>`, to the front | yes: the program listens on the loopback address where it is not told |
| `--part front`, `--part engine` | no |
| no `--policy` | no: `serve` asks for one today |

Today's `serve` therefore does not run under the chart. What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept. That a pod starts is proved only by a cluster.

## What it does not render

The chart makes no Secret, and names every image by its digest. It renders no database's address or login, no job before a roll-out, no way in from outside the cluster, no network policy, no disruption budget, no probe and no key.
