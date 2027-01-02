# The chart of a cell

**Not ready. Do not use it yet.** This Helm chart is for a cell's control plane: the program serving, as its two parts, the front and the engine, which [the decision record of the two planes](../../docs/decisions/2026-12-23-two-planes-and-work-pulled-by-a-pool.md) defines. No release of this chart is published: what is published is [the chart of each merge](#the-published-chart). The program takes all that the chart passes to it, as [what it assumes](#what-it-assumes) says flag by flag, and what the chart does not pass yet is said there too.

With your own values in `cell.yaml`, this prints, from a checkout of the repository, what the chart renders:

```sh
helm template firstorder charts/firstorder --values cell.yaml
```

For [the published chart](#the-published-chart), the file that `helm pull` wrote stands in place of the folder, so that what is rendered, or installed, is what was checked.

## The published chart

Each merge to `main` publishes this chart at `oci://ghcr.io/multistable/charts/firstorder`, under [the merge's version](../../packaging/README.md#the-image-of-each-merge), such as `0.1.0-alpha.1.17`. It is the chart of that commit, and its `values.yaml` names by its digest the image that the same merge built, so that one version of the chart names one build of the program. Every such version is a pre-release: helm takes one that is asked for by name, or by a range that admits pre-releases, as `>=0.1.0-0` does.

A tag can be pushed over, and a digest cannot. `helm pull` prints the digest of the chart that it fetched, and the attestation of that digest names the workflow that published it, `refs/heads/main` and the commit:

```sh
helm pull oci://ghcr.io/multistable/charts/firstorder --version <version>   # writes firstorder-<its version>.tgz, and prints the digest
gh attestation verify oci://ghcr.io/multistable/charts/firstorder@<digest> --repo multistable/firstorder \
  --signer-workflow multistable/firstorder/.github/workflows/image.yml \
  --source-ref refs/heads/main --source-digest <commit>
```

The certificate of the attestation names the commit, and the same command prints it with `--format json` in place of `--source-digest <commit>`, a flag for whoever knows the commit already.

`helm show values firstorder-<its version>.tgz`, of the file that `helm pull` wrote, prints the image's digest, and [an image is checked](../../packaging/README.md#the-image-of-each-merge) the same way.

## What it runs

Two Deployments of one image, each with a service account of its own:

- **The front**, `serve --part front`, which answers requests. It listens on `front.port`, on every IPv4 address of its pod and on no IPv6 one, and its Service, of the same name and port, reaches it inside the cluster. It serves its metrics, `/metrics`, on a port of their own, `front.metricsPort`, which neither its Service nor the Ingress names. `front.replicas` of it run. Its probes ask its port: whether it has started and whether it lives, at `/healthz`, which asks nothing of the database, so that a database that is away restarts no front; and whether it is ready, at `/readyz`, which does, so that a front that cannot reach its database is given no request. Ready or not, `/readyz` says to whoever asks which build the program is, by its version and the commit that it was built from, and nothing else. A start may take the 30 seconds that the program waits for its database, and the probe of its start waits 60.
- **The engine**, `serve --part engine`, which advances cards and acts outside. It listens on nothing, and has no Service, no port, no probe and no metrics. Two of it run: one holds the engine's lease and acts, and the other waits to take it. Since no probe can ask it, a roll-out counts a new engine as available only once it has run for 60 seconds, longer than the 30 that the program waits for its database before it ends, and stops no engine before a new one is available.

What keeps them up: the pods of each part are spread over the cluster's nodes, no two of one roll-out on one node where the cluster has a node for each, so that, with two or more of a part, a node that is lost leaves one of it at the least, and with one front, which `front.replicas` may give, a drain or a lost node takes it until it is placed again; and a disruption budget for each part lets a drain take one of its pods at a time, and a pod that is not ready all the same, so that one that never starts holds up no drain. Each pod asks for the share of the processor and the memory that `<part>.resources` gives, and memory asked for is memory's limit, so that no request is above its limit, and a pod is stopped past it; no limit is put on the processor.

Before them, at each install and upgrade, **the job before a roll-out**, `migrate`, under a service account of its own. It brings the database's tables to the program's shape, and makes each organisation of `organisations` that is missing, with its first admin. It is a hook of Helm: where it fails, the release fails and no Deployment changes. Its service account, the list of organisations that it reads and its network policy are hooks too, made just before it, and the last job is kept until the next roll-out's replaces it. Helm removes none of the four when the release is removed: a hook is no object of the release, and each is kept until the next roll-out replaces it, since a hook deleted sooner would take the job's own lines with it.

Each pod runs under the `restricted` profile of the cluster's pod standards: as the image's own user, 65532, with a root that it cannot write, no capability, the runtime's default system calls, and no token of the cluster's API.

**The names are fixed.** The objects of a release are named after it, as `<release>-front`, `<release>-engine` and `<release>-migrate`, and no value changes that. A role of the cloud is bound to a service account by its namespace and its name, so whoever gives each part its role of the cloud names these three service accounts.

## The way in

An Ingress, `ingress.enabled`, takes `host` over TLS, with the certificate of the Secret `ingress.secret`, which exists, to the front's Service at its port `http` alone, so that no way in reaches the front's metrics. A cluster that publishes hosts in its own way turns it off, and points its own at the front's Service.

The chart renders no route of the Gateway API. A route's kind is no kind of Kubernetes' own, the charts' checks keep the strict schemas of Kubernetes' own kinds alone, and they refuse a manifest of a kind whose schema is not kept (CHART-003), so a route waits until they keep one for its kind.

## Who reaches what

A network policy for each part, and one for the job before a roll-out, names both ways, so that what it does not name reaches none of its pods, and none of its pods reaches it. Pods of the cluster are named in `network` by the labels of their namespace and of their own, one label of each at least, since a selector of none selects every namespace or every pod; a range outside the cluster, by a range of IPv4 addresses.

- **The front** is reached by the pods of the cluster's way in, `network.wayIn`, at its port alone, and by what scrapes its metrics, `network.metrics`, at their port alone. The render fails where `network.metrics` selects every pod of the way in.
- **The engine** is reached by nothing.
- **The job before a roll-out** is reached by nothing. Its policy is a hook, made before it, as its service account is.
- **Each of the three reaches** the database's ranges, `network.database`, at the port of `database.address`; the cluster's resolver of names, `network.resolver`, at port 53; and `169.254.170.23`, at port 80: the one address at which EKS Pod Identity hands a pod the role of the cloud that its own service account is given, with which a login by `token` is signed. That address is no value, since it has one answer. A service account that was given no role gets none there, and in a cluster of another kind nothing answers.
- **The engine** also reaches `network.outside` at port 443 alone, for the forge and what else it calls over HTTPS: by default every IPv4 address but the ranges that are private, shared or of a link, in which a cluster's own pods and nodes lie. A range of `network.outside` that holds the node's metadata address, `169.254.169.254`, which hands out the node's own role of the cloud, and does not leave it out by an `except`, is refused by the schema.
- **The front** also reaches `front.signIn.outside` at port 443 alone, where `front.signIn` is given, for the issuer that people [sign in at](#who-signs-people-in) and each [by which pools prove themselves](#who-vouches-for-a-pool), which the front itself asks; where it is not, the front reaches nothing outside but its database. A range there is refused as one of `network.outside` is. A policy names addresses and never hosts, so an issuer whose addresses are not fixed needs every public one, as `network.outside` gives the engine by default. A front that was taken over can then open a connection at port 443 to whatever stands there, and so send out what it reads, so the ranges have no default, and each cell gives the narrowest that its issuer allows.

## Who signs people in

People sign in from a browser at an issuer of OpenID Connect, which `front.signIn` names. Where it is not given, the front answers at each address of signing in that it was told of no issuer, and nobody signs in from a browser. [Access's laws 52 to 57](../../docs/spec/access.md#laws) say what the front does with it.

- **Its three values are given together,** or none is: the schema refuses one that is left out. `issuer` is the name that the issuer gives itself, character by character, as the document at its `/.well-known/openid-configuration` says it under `issuer`. `client` is the id by which the issuer knows the front. `outside` holds the ranges of the issuer's host, and of each host that the same document names for its tokens and its keys.
- **The front's public address is made of `host`,** as `https://<host>`, so that the issuer sends a browser back to the host that the way in answers at. No value gives it another port, so a cell whose way in answers at one other than 443 signs nobody in; nor a path, which the program does not take.
- **At the issuer, the front is a client with no secret,** which returns to `https://<host>/v1/login/callback`. So no value here takes a secret for it: `engine.clientSecret` is the forge's app's. Nor does a value name a claim that everyone who signs in must hold, since the program asks for none.
- **What is given wrong shows late.** The front reads the issuer's name and the client's id as it starts, and does not start where one is not what its flag takes, but asks the issuer nothing until somebody signs in. So an issuer that it cannot reach, since `outside` leaves an address of it out, or that gives itself a name that differs by a character, stops no front: whoever signs in is told that the issuer is away, and the front's log says which case it is, in a line whose event is `access.sign_in`.
- **A member first signs in by the code of their invitation,** beside their address, which the issuer says that it verified, as [access's laws 25 and 37](../../docs/spec/access.md#laws) say. Whoever runs the cell makes the first admin's by `org invite`, on the database, which writes it to a new file; and no command makes a link of it yet for the app's page, `/sign-in`, to take. A member who comes for the first time without theirs is told `not_signed_in`, and the line of the front's log that says which case it is, `access.sign_in` too, is then at `info`, which the default of `FIRSTORDER_LOG` leaves out, and no value here sets another.

## Who vouches for a pool

A pool may prove itself by a token that its own cluster signs for its runner, and hold no secret. The front believes the tokens of the issuers that `front.poolIssuers` lists, and asks no other: a pool of a cluster whose issuer is not listed takes a pool token. [Access's law 70](../../docs/spec/access.md#laws) and [flow's law 127](../../docs/spec/flow.md#laws) say what the front does with it.

- **Each is the name that the cluster's issuer gives itself,** character by character, as the document at its `/.well-known/openid-configuration` says it under `issuer`. The front reads that document and the keys that it names, and nothing else of the cluster.
- **The list needs `front.signIn`,** whose `outside` is the front's one way out: it holds the ranges of these issuers too, and of the host that each names for its keys. The schema refuses a list without it.
- **What is given wrong shows late,** as for the issuer that people sign in at: the front asks none of them until a pool's runner calls. Where one cannot be reached, the runner is answered `away` and calls again. The front's log says each case, in a line whose event is `flow.pool_proof`: of a call that is refused, as one is whose pool's issuer the list does not hold, at `info`, which the default of `FIRSTORDER_LOG` leaves out, and no value here sets another.
- **No command and no endpoint keeps a pool with an issuer yet,** so today the front asks none of them.

## The keys, by holder

The chart takes each key or secret that a part holds by reference, as one key of a Secret that exists, and gives that key alone to the one part that holds it. Each but a database role's login is given as a file under `/etc/firstorder/secrets`, which a flag names. The key that each part signs with, the front's and the engine's, is always given, since neither starts without its own. The key that the front checks by beside its own, and each of the two secrets of the forge's app, is passed only where its value is given: where it is not, the part that would hold it is passed no flag and no file for it, nor, for the client secret, the client id that goes with it. A database role's password, where it logs in by one, is the variable `PGPASSWORD`, from its key, as [the database](#the-database) says:

| Key or secret | Held by | Its value |
|---|---|---|
| the key that the front signs each attempt's token with, its private half | the front | `front.signingKey` |
| one more key whose tokens the front takes, the next or a former one, its public half alone | the front | `front.checkingKey` |
| the secret that the forge's app signs each delivery with, to check each by | the front | `front.deliverySecret` |
| the key that the engine signs each work order with, its private half | the engine | `engine.orderSigningKey` |
| the forge's app's client secret, to trade a consent's code | the engine | `engine.clientSecret` |
| each database role's login | the workload that logs in as it | `database.roles.<role>.login` |

**The front's two keys are each of P-256, in PEM:** the signing key a private one, as PKCS#8, and the other a public one. The front signs nothing by the second, so its private half is given to no front, and the program refuses one that is given in the public half's place. Which key the second is, and for how long, [flow's law 59](../../docs/spec/flow.md#laws) says.

**The engine's key is one of its own,** of P-256 too, a private one in PEM, as PKCS#8, by which it signs each work order, as [flow's laws 67 and 68](../../docs/spec/flow.md#laws) say. It is never the front's, so that whoever takes over the front signs no work order, and its private half is given to no front and to no pool.

Where a part's file holds no such key, that part ends as it starts, and what it says gives the command that makes one.

**The engine is told of the forge's app by two values, both or neither:** `engine.clientSecret`, its client secret, and `engine.appClient`, the client id by which the forge knows it, which is no secret, and which the app's own page at the forge says. With the two, the engine trades a consent's code at the forge, as [landing's law 29](../../docs/spec/landing.md#laws) says. The schema refuses one without the other, since an engine that is passed one alone does not start. No endpoint keeps a consent yet, so that an engine which is told of the app has no code to trade.

**The rights of the files.** Each part runs as the user 65532, and reads the key that it signs with, and the front the secret that the forge's app signs its deliveries with too, and the engine the app's client secret, each from a file of root's only where root alone may write it, and nobody may read it but root and one group. So each part's pod asks for each file under `/etc/firstorder/secrets` with the rights `0440`, and names its own group, 65532, as the one that the files of its volumes are given to (`fsGroup`). That is what the chart renders. That a cluster gives the files so, no check here shows.

**When to give the front the app's secret.** A front that is given it keeps the forge's deliveries, and an engine of a program from before commit `e0a196984` does not know what they are: it takes neither a delivery nor anything that arrived after it for the same organisation. One upgrade changes both parts at once, and a former engine runs on until a new one is available. So:

- **On the way there,** first bring every engine of the cell to a program that knows deliveries, with no `front.deliverySecret`; and give the value in a later upgrade, once no former engine runs.
- **On the way back** to a program from before that commit, first take the value away, in an upgrade of its own; then wait until the engine has taken every delivery that was kept, which no command says yet; and only then change the program.

Nothing in the chart or in the program holds this order: whoever deploys keeps it ([`flow.md`](../../docs/spec/flow.md#laws), law 78).

The render fails where two of these values name one key of one Secret, so that no workload is given what another holds, and none one key for two things; a value that is not given names none. The keys that live in the cloud's key service, which each workload's role of the cloud may use and no Secret holds, are [to come](#what-it-assumes).

## The database

The chart takes the database's address, the certificate of the authority that signs its server's, and the cell's three database roles, and makes no database role, no database and no Secret: each is the deployment's.

- **The address** asks for TLS that checks the server's name, `sslmode=verify-full`, and names no user and no password. Each workload logs in at it as its own database role, with the authority's certificate, which is mounted from a ConfigMap that exists, as its `sslrootcert`.
- **Each workload logs in as its own database role, and is given no other's login:** the job before a roll-out as the migrations' database role, which owns the tables, the front as the front's, and the engine as the engine's. The job names the callers' database role, the front's, and the platform's, the engine's, to the migrations. The render fails where two database roles are given one name, or read their passwords from one key of one Secret.
- **What each login must be.** The deployment makes the three database roles so that each may log in, and gives each its own bound on two waits, as `ALTER ROLE <name> SET lock_timeout = '5s'` and `ALTER ROLE <name> SET idle_in_transaction_session_timeout = '10s'` do, since the program sets neither over what a database role, the database or the server sets. The front and the engine each refuse to start where a bound is off; where their database role owns a table, is a member of one that does, is a superuser or may pass every row rule by; or where a setting runs them as another database role than they log in as, or sets an organisation as a connection opens: [access's law 16](../../docs/spec/access.md#laws) says it whole. The job does not check its own: with no bound, it waits for a lock as long as another holds it.
- **A database role logs in by one of two forms.** By `password`, read from a Secret that exists, into the one workload that logs in as the database role. Or by `token`, which the program makes every five minutes, for the connections that it opens from then on, through the identity of the workload's own service account, which the deployment lets log in as the database role: `token: {}`. Since a file of values is laid over `values.yaml`, whose logins are by password, a file of values that switches a database role's login to `token` also sets that database role's `password` to null, and names the region that the database stands in, `database.region`, for which the token is signed: the schema refuses a login by `token` with no region. [`ci/values/cell.yaml`](ci/values/cell.yaml) of the repository does both, for all three.

## The values

`values.schema.json` refuses any other key, and [`ci/refused/`](ci/refused/) of the repository keeps what it refuses.

| Value | What it is | Who sets it | In `values.yaml` |
|---|---|---|---|
| `image.repository` | The registry and path that the cluster pulls the image from, with no tag. | whoever deploys from another registry | where the program's image is published |
| `image.digest` | Which image it is, as `sha256:<64 hex>`. No tag is taken, since a tag can be pushed over. | the packaging, in [the published chart](#the-published-chart) | the image that the same merge built, in the published chart; in the tree, 64 zeros, which name no image |
| `host` | The host that the cell is reached at from outside the cluster, which the Ingress names, and of which the front's public address is made, where `front.signIn` is given: a name of the DNS, and never an address. | whoever deploys | a host in `.invalid` |
| `front.replicas` | How many fronts run: one at least. | whoever deploys | 2 |
| `front.port` | The port that the front listens on and that its Service names: 1024 or more, since the program runs with no capability. | whoever deploys | 7171 |
| `front.metricsPort` | The port of the front's metrics, which neither its Service nor the Ingress names: 1024 or more, and not `front.port`. | whoever deploys | 7172 |
| `front.resources`, `engine.resources`, `migrate.resources` | What each pod asks for: `cpu` and `memory`, as Kubernetes writes them. The chart writes `memory` as both the memory asked for and its limit. | whoever deploys | `100m`, `256Mi` |
| `ingress.enabled` | Whether the chart renders the Ingress. | whoever deploys | `true` |
| `ingress.className` | The IngressClass that takes the Ingress: where it is not given, the cluster's default class does. | whoever deploys | not given |
| `ingress.secret` | The Secret that exists, of type `kubernetes.io/tls`, that holds the host's certificate and its key. | whoever deploys | `firstorder-tls` |
| `front.signingKey` | The Secret that exists, `secret`, and its key, `key`, that hold the private half of the key that the front signs with: always given. | whoever deploys | `firstorder-front`, `signing-key.pem` |
| `front.checkingKey` | The same, for the public half alone of one more key whose tokens the front takes: where it is not given, the front takes those of its own key alone. A public half is no secret, and comes from a Secret all the same, since whoever may write it decides whose tokens the front takes. | whoever deploys | not given |
| `engine.orderSigningKey` | The Secret that exists, `secret`, and its key, `key`, that hold the private half of the key that the engine signs work orders with: always given, and never the front's. | whoever deploys | `firstorder-engine`, `order-signing-key.pem` |
| `front.deliverySecret`, `engine.clientSecret` | Each a Secret that exists, `secret`, and its key, `key`: where one is not given, its part is passed none. | whoever deploys | not given |
| `engine.appClient` | The client id by which the forge knows the app, which is no secret: given with `engine.clientSecret`, or not at all. | whoever deploys | not given |
| `front.signIn.issuer` | The issuer that people sign in at from a browser, by the name that it gives itself, `https://<host>[/<path>]`: at port 443 and at no other, since the front's network policy lets it out at no other. Given with the two below, or not at all. | whoever deploys | not given |
| `front.signIn.client` | The id by which that issuer knows the front, as a client with no secret. | whoever deploys | not given |
| `front.signIn.outside` | The ranges in which the front reaches that issuer at port 443, each a `cidr` and what it leaves out, `except`, one at least. One that holds `169.254.169.254` leaves it out. | whoever deploys | not given |
| `front.poolIssuers` | A list of the issuers whose tokens the front takes from the pools that they vouch for, each by the name that it gives itself, as `front.signIn.issuer` is written, and once. Given only with `front.signIn`, whose `outside` holds their ranges too. | whoever deploys | not given |
| `network.wayIn`, `network.metrics`, `network.resolver` | Each the labels of a namespace, `namespace`, and of its pods, `pods`. | whoever deploys | the namespaces `ingress` and `monitoring`, and the cluster's own resolver |
| `network.database` | The ranges of the database's addresses, one at least. | whoever deploys | a range kept for documentation |
| `network.outside` | The ranges that the engine reaches at port 443, each a `cidr` and what it leaves out, `except`, one at least. One that holds `169.254.169.254` leaves it out. | whoever deploys | every IPv4 address but the private, shared and link ranges |
| `database.address` | `postgres://<host>[:<port>]/<database>?sslmode=verify-full`, and nothing more. | whoever deploys | a host in `.invalid` |
| `database.authority` | The ConfigMap, `configMap`, and its key, `key`, that hold the authority's certificate in PEM. | whoever deploys | `firstorder-database-authority`, `ca.pem` |
| `database.region` | The region of AWS that the database stands in, as `eu-west-2`, for which the program signs a login by `token`: always given where one of the three database roles logs in so. | whoever deploys | not given |
| `database.roles.<role>.name`, for `migrations`, `front` and `engine` | The database role's name, which the deployment made. A cell's database roles are its own, since two cells may share one server. | whoever deploys | `firstorder_<role>` |
| `database.roles.<role>.login` | `password`, with its Secret's `secret` and `key`, or `token: {}`: one of the two. | whoever deploys | a password from the Secret `firstorder-database-<role>`, key `password` |
| `organisations` | A list of the cell's organisations, each its `id`, as `example`, and its first admin's email address, `admin`. | whoever deploys | none |

**A placeholder is not deployed.** The digest of 64 zeros passes the schema, so that the chart renders with its own values, and names no image, so that the registry refuses the pull and no pod of it starts. In [the published chart](#the-published-chart) the packaging has written over it the digest of the image that the same merge built, and the merge's version over `version` in `Chart.yaml`; neither is written in the tree. Likewise the cell's host and the database's end in `.invalid`, which never resolves, and no ConfigMap or Secret that `values.yaml` names exists until a deployment makes it, so that no pod that logs in starts and no certificate is served for the host. The Secrets of `front.signingKey` and of `engine.orderSigningKey` are two of these: until each is made, a pod of its part waits for it, and nothing signs. So an upgrade from a chart that gave the engine no key renders with no value more, and waits where the Secret `firstorder-engine` is not there: no new engine starts, and the engines that run go on, since a roll-out stops none before a new one is available. It goes on once the Secret is made. Make it before the upgrade: a front of the new version hands out no work order that is not signed, and the engines that still run sign none. What they left unsigned, the first new engine that takes the lease signs, as [flow's law 67](../../docs/spec/flow.md#laws) says, and nobody has to do anything for it. The database's range is kept for documentation, so that a policy rendered with it reaches no database.

## What it assumes

What the chart passes to the program, flag by flag, and whether the program of the same commit takes it:

| The chart passes | Built |
|---|---|
| `serve` | yes |
| `--listen 0.0.0.0:<front.port>`, to the front | yes: the program listens on the loopback address where it is not told |
| `/healthz` and `/readyz` on the front's port, which its probes ask | yes |
| `--metrics 0.0.0.0:<front.metricsPort>`, to the front: `/metrics` alone, on a listener of its own | yes |
| `--part front`, `--part engine` | yes |
| no `--policy` | yes |
| `--database <address>`, to each part and to `migrate`, with the database role's name as its user | yes |
| `sslmode=verify-full` and `sslrootcert=<path>` in the address | yes: the server's certificate must name the address's host and be signed by the authority, or by one of the system's roots, those of the image, which count too. A version of the database's driver that leaves them out is taken with a test that a certificate of another root is refused |
| the variable `PGPASSWORD`, to a workload whose database role logs in by password | yes |
| `--database-login token`, to a workload whose database role logs in by `token`, and nothing of the login to one whose role logs in by password | yes |
| the variable `AWS_REGION`, to the front, the engine and `migrate`, where `database.region` is given | yes |
| `migrate` | yes |
| `--callers-role <name>`, `--platform-role <name>`, to `migrate` | yes |
| `--organisations <file>`, to `migrate`: a list of JSON, each with its `id` and its `admin` | yes |
| `--signing-key <file>`, to the front, always; `--checking-key <file>`, to the front, where `front.checkingKey` is given | yes: a front that is given no signing key does not start |
| `--order-signing-key <file>`, to the engine, always | yes: an engine that is given none does not start |
| `--issuer <name>`, `--client <id>` and `--public-address https://<host>`, to the front, where `front.signIn` is given | yes |
| `--pool-issuer <name>`, to the front, once for each of `front.poolIssuers` | yes |
| `--delivery-secret <file>`, to the front, where `front.deliverySecret` is given | yes |
| `--client-secret <file>` and `--app-client <id>`, to the engine, where `engine.clientSecret` and `engine.appClient` are given | yes: an engine that is given one without the other does not start |

The keys that live in the cloud's key service are to come, each with the change to the program that first uses it, and the chart names none of them yet: the key that signs attempt tokens and gateway tokens, the front's, which today is the file of `front.signingKey`; the key that signs work orders, the engine's, which today is the file of `engine.orderSigningKey`; each of the two to be passed by its id once the program takes one; the forge's app's private key, the engine's; and, with the first desk, the desks' secrets and the key that seals what the engine keeps. So is the front's way out to the key service, which its policy does not name yet; and so is the way out at port 443 to the cloud's token service, which a login by `token` needs where the cloud gives the workload its role by web identity, and which the front's policy and the job's do not name yet.

Where the cloud gives a workload its role by web identity, the workload's service account carries an annotation that names the role, for which the chart has no value yet. The job's service account is a hook, made again at each roll-out, so an annotation added to it by hand does not last.

What the program checks, and the schema cannot: `migrate` refuses two organisations of one id when it reads them.

A login by `token` is signed for the region that the database stands in. The chart gives it from `database.region`, as the variable `AWS_REGION`, which the program reads first, so that no login rests on whether a cluster names a region to its pods. Where the values name none, no such variable is rendered.

Today's `serve` takes all that the chart passes either part, and today's `migrate` all that it passes the job. What the chart's checks prove is what it renders: each manifest held to the strict schema of its kind, at each version of Kubernetes whose schemas are kept. That a pod starts, and that a policy binds, are proved only by a cluster: a cluster that enforces no network policy ignores them; a pod may start before its policy is in force; and, where the cloud hands a pod its role through the node's agent, at the address that each policy names, whether a login by `token` succeeds is the cluster's to say. A login by `token` whose role comes by web identity is no cluster's to show: it needs the way out to the token service that is [to come](#what-it-assumes).

## What it does not render

The chart makes no Secret, and names every image by its digest. It renders no route of the Gateway API, and no key that the cloud's key service holds.
