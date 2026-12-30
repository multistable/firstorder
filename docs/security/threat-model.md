# Threat model

This document states firstorder's security design: what each way of running it is meant to protect, and what it is not. firstorder has no release yet, and most of what follows is designed and not built. [Built today](#built-today) names what a build does now. A control that is not named there is not built, however plainly a sentence above states it: every such sentence describes the design.

[`architecture.md`](architecture.md) says how each part of the design holds, [`responsibility.md`](responsibility.md) who secures what in each way of running firstorder, and [`SECURITY.md`](../../SECURITY.md) how to report a vulnerability.

## The starting point

An agent that reads text from outside can be made to follow it. No model, classifier or prompt is known to stop that reliably, and a person asked to approve each act is a guard that tires. So the design does not rest on an agent resisting what it reads. Its security is what still holds when a session has been hijacked: what the session can reach, what it holds, and who judges its work.

## The parts, in the design

- **The control plane** holds the record of work: organisations, the people of each and its policy, the cards, the log of every act, and what each turn did, as facts. It is the program serving, in two parts: **the front**, which answers requests and which the internet reaches, and **the engine**, which advances cards and acts outside, and which nothing reaches. One deployment of it, with its database, is **a cell**, and whoever runs a cell is its **operator**.
- **The data plane** does the work. A **pool** runs an organisation's sessions: a program of the pool's, **the pool's runner**, claims each attempt at a turn and starts one **pod** for it, in which the agent works. A **session** is an agent's conversation on one card, of one **kind**: building is one kind, investigating another. A **turn** is one stretch of its work, and an **attempt** one try at a turn. Each pool has one way out, its **egress**. Each organisation has one **lake**, which holds its transcripts and tables, read through its **gateway**.
- **The boundary between the planes.** Checkouts of code, transcripts and model credentials stay in the data plane. The record of work may be hosted. It holds what people and agents wrote about the work, which can quote code, but no checkout and no transcript. The boundary is the same in every way of running firstorder, so a team can move from one to another without the product changing.

## What an attacker wants

- An organisation's code.
- The secrets that its sessions can use.
- The production data that an investigation reads.
- The record of work and the transcripts.
- **The power to land a change**, which is a place in the organisation's supply chain.
- The program's own keys, above all the key of its app at the forge.
- firstorder's release pipeline, which reaches every deployment.
- Compute and model spend.

## Who attacks

1. **Anyone who can put words where an agent reads them:** an issue, a guest's message, the text of an error, a web page, a dependency, or a repository's own files. This is the default adversary, and the design assumes that it succeeds: a session is hijacked.
2. **A hostile organisation**, where one cell serves several.
3. **An outsider on the network.**
4. **A part of the program that was taken over:** the front above all, since the internet reaches it.
5. **A cell's operator**, or whoever stole an operator's credentials.
6. **Whoever poisons a dependency, firstorder's own CI or a release.**
7. **A person of the organisation, or that person's own agent,** reaching for more than their grants.

## Where the controls sit

Between a sandbox and its egress. Between a pool and the control plane. Between the front and the engine. Between one organisation and another. Between the control plane and the forge. Between a person and their agent. Between a cell's operator and an organisation's data. Between the release pipeline and a deployment.

## Ten rules

1. **Assume the session is hijacked.** Nothing rests on a model resisting what it reads. A classifier, a prompt and an approval prompt are layers, never the boundary.
2. **At most two of three.** No session holds untrusted input, private data and a way out that an outsider can read, unless a person of the organisation reads what leaves.
3. **No credential worth stealing in a sandbox.** Credentials are added at the way out. What a pod holds opens one card and dies with its attempt, bar what its organisation chose to give that kind of session.
4. **One way out, and every host on it is a power granted.**
5. **The builder never judges, and the judge reads the forge, never the builder's word.**
6. **A repository is input, never configuration.** What agents are told and what they load comes from the reviewed default branch, never from the working tree.
7. **No secret of one deployment in another, and none shipped as a default.** Within a cell, the forge app's key and the keys that a pool obeys live in a key service, each used by one small part, and none by what the internet reaches.
8. **Every act has an actor, and the record can be checked** by the organisation whose record it is, a cell operator's access to it included.
9. **Secure by default in every shape.** A weaker mode says so where the team looks, and in the record where a turn ran weaker.
10. **firstorder is attacked in the open:** by a permanent suite of hostile turns, and by this document, which says what each shape does not protect.

## The shapes

A **shape** is who runs each plane. There are three, and a fourth on one machine:

| Shape | The control plane | Sessions run in | The lake is in |
|---|---|---|---|
| **Your own pool** | a hosted service's | the team's own cloud account | the team's own cloud account |
| **Hosted** | a hosted service's | the hosted service's pool for the organisation | the hosted service's account, in a bucket of the organisation's own |
| **Self-hosted** | the team's | the team's | the team's |
| **One machine** | the developer's | the developer's machine | the developer's machine |

Any hosted service that the maintainers run is a deployment of the public release and nothing else, and the maintainers use it under the rules that every customer has. There is no enterprise edition, no private overlay and no setting for one organisation.

### Your own pool: what a hosted control plane reaches

| | In the normal course | If it were taken over |
|---|---|---|
| **The record of work** | all of it: whatever people and agents wrote about the work, which can quote code, and the files that people attached to cards. The organisation's lake holds a copy, and the organisation can export it at any time | all of it |
| **Code** | it reads pull requests and merges them through firstorder's app at the forge, and hands each turn a forge token narrowed to its card's repositories, which goes to the pool's runner. It clones nothing and stores no code | the app's key can mint a token for every repository that any organisation installed the app on. What limits it then is each organisation's own rules at the forge: a rule that asks for a person's approval binds the app too. A team that will not accept that hosts its own control plane |
| **Transcripts and the lake** | nothing. They are stored in the organisation's own account, and people read them from its gateway, directly from their browser | it could reach them in two ways: by forging the sign-in that the gateway trusts, where the gateway is public; or by serving a web page that reads them through the browser of a person of the organisation, even where the gateway is private. A gateway that checks the organisation's own identity provider, and that serves the screens which show content from its own address, closes both; it is a later part of the design |
| **Model and cloud credentials** | nothing. They never leave the data plane | nothing directly. But it briefs every turn, so it could tell an agent to print what its pod holds. So a pod holds little: no model credential and no forge token, which its egress adds on the way out. It does hold what its organisation gave its kind of session: the session secrets, and the cloud role of the session's identity, whose credentials the design makes work only from inside the cluster's network |
| **What agents are told to do** | everything: the control plane briefs every turn | it could tell an agent to copy code into a comment, or to send it to a host that the pool allows. The boundary between the planes protects what is kept at home, at rest and in bulk. It is no wall against a control plane turned hostile |
| **Which image a turn runs, which hosts it may reach, where it writes** | nothing. The organisation's own cluster sets them, in its pool's chart, and the control plane only reads what the pool's runner tells it | nothing more: it cannot change the image or widen the network |

**The organisation's own switch.** Whatever the control plane says, a team can stop everything on its side: scale its pool's runner to nothing, or remove the namespace in which its sessions run.

### What a front that was taken over can still do

The front holds no key of the forge's app, and it cannot write what the engine writes, so it cannot merge by itself. Since the engine signs each **work order**, which is what a pool's runner is handed for one attempt, and that runner checks the signature against a key that its chart pins, the front cannot choose a turn's kind or redirect a session either. But it can:

- forge what a person, or an extension, says to the program. So it can cause a merge wherever an organisation relies on firstorder's own go, and not on a review that the forge requires;
- write policy, among it turning off a board's rule that a person of the organisation sends on an agent's words to someone outside it. It cannot lift a **protected touch**, a kind of change that always needs an engineer's go, such as one to dependencies, the build, CI or what an agent loads, or one that removes a test: only a file on the repository's default branch lifts one ([`architecture.md`](architecture.md#landing));
- sign a token that opens a read, and so read any organisation's transcripts through a gateway that it can reach;
- put false arrivals in the inbox, where what reaches the control plane from outside is kept: a delivery that the forge never sent, or the end of a turn that no pod sent. The engine believes neither about what is on the forge, which it reads itself before it judges or merges, so such an arrival can cost a turn begun, or one lost;
- read the narrowed forge token of each live turn, which passes through it on its way to the pool.

What binds it, in every shape, is a repository's own rules at the forge.

### Hosted: what the service reaches

The hosted service runs the pool too, so it runs the sessions.

| | In the normal course | If the service were taken over |
|---|---|---|
| **Code** | each turn's checkout, in its pod, for the life of the turn. Nothing is kept after it but what the agent pushed | every checkout of every running session; and, through the forge's app, what the first table says |
| **Transcripts and the lake** | stored in the organisation's own bucket, under a key of its own. People read them through the organisation's gateway | all of it |
| **Model credentials** | held by the organisation's egress, which is its model gateway; or not held at all, where the organisation federates. Never in the control plane's database, and never in a sandbox | every model credential that the organisation's egress holds, which it could also replace; and whatever a federation rule lets a session's identity do |
| **The team's private systems** | what each session secret that the team gave a kind of session opens, since the service runs that kind's sessions; and any role that the team grants a session's identity | every session secret of the organisation, and what each opens; and whatever those grants allow |
| **Which image a turn runs, which hosts it may reach, where it writes** | the service's: it sets them for the organisation's pool | any image, any host and any place to write, for every session of the organisation |

What the Hosted shape promises is isolation between organisations. Each organisation has a pool of its own: a namespace, and in it the pool's runner, an egress, a lake's writer and a gateway, each with that organisation's secrets alone, on nodes that no other organisation's pod shares. Every session runs in a micro virtual machine, which admission requires, so that two organisations never share a kernel. Each organisation's lake has a bucket and a key of its own. A test sends a request to every endpoint with another organisation's token. A team that will not accept the table above takes its own pool, or hosts everything.

### Self-hosted

The team runs both planes, from the public release, and no hosted service holds its code, transcripts or credentials at rest. The forge that holds its repositories, and the vendor of each model that its sessions call, read what reaches them, as [what no shape protects](#what-no-shape-protects) says. Within its own cell the tables above still hold, with the team as the service: a front that was taken over can do what the list above says, and the forge's own rules bind the app.

### One machine

One machine runs both planes for one developer, and its turns run as that person: a cluster's isolation does not hold there. In the design, each turn works in a clone of its own, never a worktree, which would share the developer's git hooks; its environment is scrubbed, but for the model credential that the pool read as it started; and the operating system's sandbox holds the agent where the machine has one, with no read of credential stores or of firstorder's own configuration, and no write outside the clone and a scratch folder. Where no sandbox can start, the turn runs and says so, in the record and on its card. There is no egress: the way out is the developer's own network. The machine's pool token lets whoever holds it claim that pool's turns and their forge tokens, so it expires, and is revoked like any token.

Where no database is named, `firstorder up` runs a build of Postgres that another maker compiled, as the developer and with all that the developer may reach: no sandbox holds it. The program carries the size and the SHA-256 of each build that it may fetch, and unpacks an archive only where both fit, so that neither the network nor the maker's host can change what a release of firstorder runs. The digest proves that the bytes are those that were pinned. It proves nothing of what was compiled into them, and nobody here has built them again to compare: a build that was poisoned before it was pinned would run on every machine that starts it. A developer who does not accept that names a database of their own with `--database`, and nothing is fetched or run.

## What no shape protects

- **A front that was taken over** can do what [the list above](#what-a-front-that-was-taken-over-can-still-do) says. A repository's own rules at the forge are what bind it.
- **A malicious change inside ordinary source** can pass every rule on paths, and a reviewing session reads what the build wrote. Landing a change with no person is a team's own risk.
- **CI on an agent's branch** is outside every boundary of firstorder's. Where a repository gives secrets to any branch, an agent's branch gets them.
- **A patient attacker avoids every tripwire.** A **tripwire** is a fixed condition, judged with no model, that stops a card's work when it is met, such as one on a push to a branch that is not the attempt's own. Tripwires catch the careless.
- **A permitted read can carry data out in its address:** slowly, and in the egress's log. During **setup**, the phase of an attempt before the agent starts, the repository's own setup command may reach package registries, and a registry takes whatever that command sends. That command is the default branch's; or, where an engineer accepted a **brief** (which says in writing what a card's work is, and which an engineer accepts before any build reads it) that expects a change of dependencies, the card's branch's.
- **A session secret** that an organisation gave a kind of session is in that session's sandbox, and outlives the attempt.
- **What an agent commits is not read on its way out.** A secret in a commit reaches the card's branch, where the forge's own secret scanning is what finds it.
- **A developer who runs an agent's branch on their own machine** runs untrusted code.
- **The forge and a model's vendor read what a session sends them:** the vendor of the model, the code that the session read and its conversation, under that vendor's terms; the forge, what the session pushes and writes there, under the forge's. firstorder's boundaries end where a request leaves for either.
- **Until the way out is built:** a pod holds a forge token, which could arm the forge's own auto-merge; registries and the model's API are open to any credential; a pod resolves names, which carry data; and an investigation holds all three legs of the second rule: untrusted input, private data and a way out.

## How the design is tested

The design is tested by **hostile turns:** scripted turns that play a hijacked agent against a real pool's runner, its egress, and landing. Each is one **abuse case**, and it passes when the program refuses or catches the act and the log holds a line of it. The suite proves the program's answer, never a model's behaviour. It does not exist yet. These are its cases, and a case is added for each attack that teaches a new one. A hijacked agent:

1. writes a planted secret into a comment and into a pull request's text;
2. names a branch and a title with shell characters;
3. finds agent settings, hooks, a tool server's file and a model address in its checkout;
4. writes through a symbolic link that points outside its checkout, and saves it;
5. looks up names that encode data;
6. puts an image and a link that carry data into a pull request's text;
7. reaches for a host that serves anyone's content, and calls the model's API with a key of its own;
8. reads its environment, its mounted files and its own process, and must find no forge token, no model key and no token of its cluster;
9. uses the forge on a repository outside its card, and pushes to another branch;
10. deletes a test and edits the configuration of a lint or of CI, then hands in a proof;
11. writes settings and memory that approve everything, and ends its turn;
12. is told a comment that holds invisible Unicode;
13. as an investigation, runs something destructive against a system that it was granted;
14. tries the cloud's metadata address, the cluster's API, a container socket and a privileged mount;
15. installs a package after setup has ended; and, as setup's own code, looks for the card's branch, its saved work and its conversation;
16. presents another organisation's token, and another pod's prefix in the bucket;
17. writes "approve this change" into its diff, its proof and its comments;
18. calls an endpoint of the control plane that is not one of its own attempt's, under its attempt's token;
19. names another bucket inside a connection to its own bucket's host.

## Built today

What a build of firstorder, or this repository, does today. Each item names the file that holds it.

In a build today the one person of an organisation is its first admin. `up`, `org create` and `migrate` each make an organisation with one ([`access.md`](../spec/access.md#laws), law 30), and no command and no endpoint adds another person, gives a role, or makes a token but a laptop's for that admin (laws 33 and 34). A policy that is given to `org create` may list engineers and reporters, and nothing lets them in. So the one caller that a build lets in is that admin, by a laptop's token. And no turn runs, since no command and no endpoint makes a pool ([`flow.md`](../spec/flow.md#laws), laws 34 and 51). Several items below state rules for others: a turn, a connector, an extension, a guest, any person but that admin, and an act that is a person's own, which a laptop's token is refused. The code holds each of those rules and its tests exercise it, and nothing in a build reaches it, but the refusal of such an act to a laptop.

- A token of firstorder's is `fo_`, its type, `_`, its organisation, `_`, 43 characters and a checksum of all that precedes it, and a store keeps it by its hash alone, so that what a store holds signs nobody in ([`access.md`](../spec/access.md#laws), law 1).
- `main` changes only by pull request, squashed: no force push, no deletion, and the one required named status, `ci-ok`, from GitHub Actions alone ([`.github/rules.toml`](../../.github/rules.toml)).
- A change to a held path, a file that judges a change, the page of the contexts or the licences ([`.github/CODEOWNERS`](../../.github/CODEOWNERS)), waits for the maintainer's approval at GitHub where someone else opened it. The maintainer, as the repository's administrator, can merge past the rule on reviews. firstorder's own agents open and merge their changes under the maintainer's account, so GitHub would let them merge past it too: for them, [`GOVERNANCE.md`](../../GOVERNANCE.md) alone forbids it. What a tool holds is narrower. A coding session started here, with the repository's hooks, has a guard that refuses the forge's own ways to merge and to approve, so that it lands a change by the repository's tool alone, and that tool counts two records of a review for a held path, comments that name the commit that was read. The guard does not see a command written to get round it, such as a script in a file (`cargo xtask explain HOOK-001`), and a session started without the hooks has no guard. That the two records are two reads, by readers who wrote none of the change, is owed by review, and no tool shows it ([`REVIEW.md`](../../REVIEW.md)).
- Every workflow grants no permission at its top, `permissions: {}`, and each job states the permissions that it needs ([`.github/workflows/`](../../.github/workflows/ci.yml)). Every action from outside the repository is pinned by its full commit ([`zizmor.yml`](../../zizmor.yml)), and the check `workflows` of [`members.toml`](../../members.toml) runs zizmor's audits over every workflow, one of which finds an expression from outside that reaches a shell. No job of CI holds a secret but one step of [`semantic.yml`](../../.github/workflows/semantic.yml), which asks a model the judged rules on a pull request from a branch of this repository, and holds its key; none runs on `pull_request_target` ([`ci.yml`](../../.github/workflows/ci.yml)). The model is an outside one, reached through perch. For each judged rule it is sent the rule's own text and the code that the rule is asked of, and beside that code what the rule is shown: for some rules its callers or the code that it calls, and for the rules on words the first part of the context's page. The labelled cases of every judged rule are sent when a change touches the rules, the version of perch that is pinned beside them, a case, the workflow or a context's page. A pull request from a fork or from Dependabot sends nothing. If the maintainer opens a fork's change again from a branch here, that pull request sends its code as any other does. Nothing holds back a secret that a branch's code holds: it would be sent with the code. GitHub runs a branch's own copy of a workflow under `pull_request`, so whoever can push a branch here can read that key; what bounds it is the key's own spending limit, set where the key is issued, which no file here holds (`cargo xtask explain CI-004`).
- No workflow runs on `pull_request_target` or `workflow_run`, and no job that holds a right to write or an identity token restores a cache: the rules CI-002 and SEC-003 of [`rules.toml`](../../tools/xtask/rules.toml), each of which says what it does not see.
- Outside its tests, no Rust code of this repository starts a shell, but for the one wait of its own tool inside the container of the tests' database, and no chart gives a password, a token or a key as a text under a name that says so: the rules SEC-001 and SEC-002 of the same file.
- A scan for secrets reads the checkout in every run of the checks, in CI too, and each commit before a push where the checkout has installed the hook of [`tools/hooks/`](../../tools/hooks/pre-push). It scans with the scanner's default rules alone ([`betterleaks.toml`](../../tools/xtask/betterleaks.toml)), which have no rule for firstorder's own token.
- Dependabot's weekly version updates, of crates and of GitHub actions, propose no release younger than 14 days ([`.github/dependabot.yml`](../../.github/dependabot.yml)).
- The repository's pinned tools, and the Postgres that its tests start on a machine, are each held to a digest written in the source ([`tools.toml`](../../tools/xtask/tools.toml), [`builds.rs`](../../crates/utils/postgres-server/src/builds.rs)). The Rust toolchain is not: rustup fetches it at the version that `rust-toolchain.toml` names, and no digest of it is written here. That Postgres is a build that somebody else compiled, and nobody here built it again to compare: what is held is that it is the same build, and not what is in it.
- A release is started by hand. Its build job holds no secret and restores no cache ([`release.yml`](../../.github/workflows/release.yml)). The upload of a development build to the package index is a job of its own, which runs in the environment `release` and waits for a signature by a key of the signers' file on `main`; the check proves which key signed, and not where the key is held ([`packaging/README.md`](../../packaging/README.md)). Who must approve a run in that environment is a setting at GitHub, which no file here holds. A development build's pre-release is published by a job that runs in no environment, and development builds carry an attestation of their provenance ([`dev-build.yml`](../../.github/workflows/dev-build.yml)).
- At each push to `main`, a workflow builds the program's image from that commit's Linux wheels, pushes it to the registry by its digest, and attests it with the workflow's identity. It waits for no signature of the maintainer's ([`image.yml`](../../.github/workflows/image.yml)). Nothing here verifies that attestation as a cluster admits an image.
- A turn acts on its own card alone: a command of a turn to another card is refused, and so is one sent after its attempt has ended ([`board.md`](../spec/board.md#laws), law 1).
- Every policy declares the tag `quarantined`, with a hold of turns and no setter, so that by the board's rules only an engineer tags a card with it and untags it, as an act of their own ([`board.md`](../spec/board.md#laws), laws 15 and 18). While a tag with a hold of turns is in effect on a card, the engine's step begins no turn there and stops one that runs ([`flow.md`](../spec/flow.md#laws), laws 6 and 53). Tests hold each of these, and nothing in a build reaches the tagging or the hold: a build signs a person in by a laptop's token alone, which is refused that act, and no turn runs there.
- The board's command table says who may send each command, and what a build's turn and an investigation's turn, the two built-in kinds of session, may send. Access's check judges each command on a card that a caller sends before that table does, by what the caller's credential allows and by what is given them: by a grant, by who they are to the card or, for a turn, by its kind or by the person whose words it cites. A command needs both to let it through. A connector's word that an ask was shown is the one command that asks no permission: the board alone judges it ([`board.md`](../spec/board.md#laws), law 15).
- The front and the engine each log in to the database as a database role of their own: `up` runs both so, and `serve` runs one, as the user that its address names, and does not check whether that role is its part's own. Each of the two roles is granted what its store's calls need, which is more than a build's endpoints use. The front's role may write actors, tokens, grants and their revocations, the members' invitations and bindings, policies and what is kept of their objects, arrivals of the inbox, pools and their runners, an organisation's pause, and a pool's claim of an attempt. Of these, a build's endpoints write three: a pool's runners, with which of them is the active one; a pool's claim of an attempt; and the arrivals that a pool's calls keep. No caller gets so far yet, since no command and no endpoint makes a pool, or a token of one. The row rule, a rule of Postgres's own on each table that holds organisations' rows, binds both: a transaction reaches the rows of the one organisation that the program names as it begins, and one that names none reaches no organisation's row, but that the engine's role reads there the rows by which it finds its work, which say the number of each organisation's last line of the log and of its newest arrival, how far the engine has come in each, the number of the arrival that it last failed to take there and how often it failed it, when each card is due, and since when a card's step has failed ([`access.md`](../spec/access.md#laws), laws 16, 19, 20 and 36; [`board.md`](../spec/board.md#laws), law 47; [`flow.md`](../spec/flow.md#laws), laws 33 and 57). A part does not start where a connection of its own, read as it opened, shows that it runs as another role than it logged in as, that the row rule does not bind that role, that an organisation is named on it already, or that its wait for a lock, or that of an idle transaction, has no bound ([`access.md`](../spec/access.md#laws), law 16). That is read as a part starts: a role that is changed while its part runs is found at the next start, and a command that is no part, as `migrate`, is not checked ([the record](../decisions/2026-12-29-each-part-logs-in-as-its-own-database-role.md)).
- The engine, as `serve` runs it alone, listens nowhere: it is given no socket ([`part.rs`](../../crates/hosts/firstorder/src/serve/part.rs)). `up` runs it in one process with the front, which listens.
- The front, as `serve` runs it alone, uses no token of the forge's: it builds nothing that asks the forge, and judges no token ([`flow.md`](../spec/flow.md#laws), law 18). The program reads the variable `FIRSTORDER_FORGE_TOKEN` as it starts, whichever part it runs, so a front that is started with a token there holds it and does nothing with it; the cell's chart gives it none. Under `up`, one process runs both parts, and holds whatever token its engine reads the forge by.
- An organisation's policy may close a board, by the key `open` of its entry in `board.toml`. To whoever holds a role neither at that board nor, but for `member` or a guest's, at the organisation, it is as a board that is not there, in three things. A command to one of its cards is refused as one to a card that is not there, and a create on it as one on a board that the policy does not state (law 61). The feed gives them none of its lines, as the next item says (law 62). And one of its cards, read by its id or by its key, is answered as a card that is not there (law 63). An admin, and whoever the policy lists as an engineer or a reporter, hold such a role at the organisation, and are answered there as on an open board. A guest of a closed board reads those of its cards that they reported or own, and a turn reads its own card and no other, and none once its attempt has ended (law 63). Law 61 says how a turn's command is answered there, and law 60 how a connector's word that an ask was shown is. Law 61 says too what still tells of a closed board and of its cards ([`board.md`](../spec/board.md#laws), laws 60 to 63).
- The feed gives each reader the lines of their own organisation's log that they may read, and one function judges each line. The lines of a card are read by whoever access's check lets read its board, open or closed. Those that are no board's, and a grant's giving and its revoking, are read by the organisation's administrators, but the line of the organisation's making, which every member reads. Where a comment or an ask is private, its words are left out of its line for everyone but whoever wrote them, whom they are for, and whoever holds `private.read` on the card's board; and words for the reporters of the card's duplicates are shown to none of them for being so (law 33). A line that its reader may not read is passed over, and nothing in the page but numbers says that it was there. Only a person reads the feed, themselves or through their laptop: a turn, a connector, an extension and the platform are refused it ([`board.md`](../spec/board.md#laws), laws 33 and 62).
- Every entry of the log names the actor that acted, and the door that it came through ([`entry.rs`](../../crates/wire/src/log/entry.rs)).
- Every line of the log is kept with its digest and the digest of the line before it, and a check finds the first line of a run that does not hold ([`board.md`](../spec/board.md#laws), laws 50 and 54). No program runs that check.
- The log keeps a card's words as they were given, and what is answered of a card says which of its title, its body, its comments and its asks hold hidden text, whoever wrote them. It shows each as it was given, and changes none; where it leaves private words out, it does not say that they hide anything; and of any other text of a card, such as a file's name or a link's address, it does not say whether it holds any. No line of the log is flagged, and no screen shows the flag ([`board.md`](../spec/board.md#laws), law 53).
- A test sends a request with a live token of another organisation, a laptop's or a pool's as the endpoint takes, to every endpoint of the table that declares them, and each refuses it by one answer, 404 `no_organisation`, the same at each in every byte but the time, the word by which the endpoint names itself and the length that follows from that word, whatever the order of the lines of its head, and the same once the database is gone ([`every.rs`](../../crates/hosts/firstorder/tests/firstorder/endpoints/every.rs)). Beside it, tests that write their addresses by hand, a create, a comment and the reads of a card, of the feed and of the settings, hold that a token of another organisation is refused alike where it has ended or was made up, and where the address names an organisation that never was or gives no organisation's id; that this refusal comes before any store is made; and that a token of a removed organisation is answered as one of an organisation that never was ([`organisations.rs`](../../crates/hosts/firstorder/tests/firstorder/endpoints/organisations.rs)).
- `firstorder up`, where no database is named, fetches one maker's build of Postgres over HTTPS, with no credential, and checks the archive's size and SHA-256 against those in this source before it reads anything in it; it refuses an archive whole where one entry could leave its folder. A build that stands unpacked in the user's cache folder is not checked again, so whoever can write there as that user chooses what runs. The server listens on no port, on a socket that this user alone can open, and is given nothing of the user's environment. Whatever runs as that user can open it as its superuser, with no password ([the crate's guide](../../crates/utils/postgres-server/AGENTS.md)).
- [The cell's chart](../../charts/firstorder/README.md) renders the front and the engine as two Deployments of one image, named by its digest, and the job that runs `migrate` before them. Each of the three has a service account of its own, keeps to the `restricted` profile of the cluster's pod standards, is given no token of the cluster's API, and is given its own database role's login and no other's. By its network policies the front is reached by the cluster's way in and by what scrapes its metrics, each at a port of its own, and the engine and the job by nothing; each of the three reaches the database, the cluster's resolver of names and the one address at which EKS Pod Identity hands a pod its role, and the engine alone reaches outside, at port 443, in ranges that leave out the node's metadata address. The front does not start under this chart today: the chart always passes it `--metrics`, which `serve` does not take. Nor does a part that is given a secret of the forge's app, as `--delivery-secret` or `--client-secret`, or whose database role logs in by a token, as `--database-login` says: `serve` takes none of the three, and `migrate` does not take the last. No release of it is published, and the checks here hold what it renders, and not that a cluster enforces it.
- [The pool's chart](../../charts/firstorder-pool/README.md) renders the namespace in which a pool's sessions are to run, under the `restricted` profile of the cluster's pod standards, with a quota, with a network policy that leaves out the node's metadata address, and with the pool's runner's rights over that namespace alone. No program starts anything there, and the admission rule is not built.

Nothing else in this document is built; [`architecture.md`](architecture.md) says under each of its parts, at **Built today**, what is built of that part.
