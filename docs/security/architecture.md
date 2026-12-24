# Security architecture

This document describes the architecture that is meant to hold when an agent has been hijacked. It is a design: almost none of it is built. Each part says what abuse it answers and ends with what of it a build has today. A sentence that its part's ending does not name as built describes the design, whatever its tense. [`threat-model.md`](threat-model.md) defines the parts that this document names (the control plane, the program that holds the record of work, and its front and engine, a pool and the pool's runner, a pod, a session, a turn and an attempt), and says what each shape protects.

The design rests on one assumption: an agent that reads text from outside can be made to follow it. So each part below limits what a hijacked session can reach, what it holds, and who judges its work, and none of them rests on the agent resisting what it read.

## The rule of two, by structure

**The abuse:** an agent reads a stranger's request, also reads private data, and writes that data where the stranger can read it.

A build always reads untrusted input: the repository, its dependencies and its tests. An investigation reads a stranger's request, and may read production data. So the rule that no session holds untrusted input, private data and a way out that an outsider can read is kept by what a session is given, in four parts.

1. **A session has a classification:** public, internal, confidential or restricted, the highest of what it reached, as its egress saw it, and not of what it could have reached. A private repository's code is internal, and a public one's public. The classification is the session's, so a new attempt of the session starts with it. Where there is no egress, as on one machine, it is what the session's kind may read.
2. **Words that leave are held.** What a session writes after it reached confidential data (a comment, an ask, a **brief**, which says in writing what a card's work is, or a **hand-over**, what an investigation writes for a build of the same card that asked it for a fact) is held: kept as a private comment to the card's engineers, which says whom it was meant for. A person of the organisation passes it on, as written or edited, as their own comment, which names the held one. So a hand-over that answers a build reaches the build through an engineer, and never by itself. On an **outward** card, one that someone outside the organisation can read, the same holds for every session, whatever it reached. Nothing is refused: the session is told that its words are held, so that it does not try again. The program's own fixed sentences (heard, accepted, declined, done) still go out by themselves. Whoever may change a board's policy may turn the rule off for that board, by name, and that change is a recorded change of the board's policy. The cost, said plainly: an outside reporter's answer, and a confidential investigation's, wait for a person of the organisation.
3. **Repositories.** A session's writable repositories are at least as private as every repository in its checkout. A card that would change a public repository and read a private one is split, so that the public change is made by a session whose checkout is public. A card's own text is written by people of the organisation alone, and an engineer accepts a brief before any build reads it.
4. **The way out closes** as a session reaches more: the phases of [the egress](#the-egress-one-way-out).

A pool whose list gives general hosts to a kind that may read confidential data says so in its status. It warns, and refuses nothing.

**Built today:** nothing of this part.

## The egress: one way out

**The abuse:** a hijacked agent sends what it holds to a host of its choosing, through a name lookup, through the model's API under someone else's key, through a pull request's text, or through the one proxy that it was allowed.

Every pool has an **egress**, its one way out, in every shape. In a hosted pool each organisation has its own.

- **The network.** A pod can open a connection to its egress, and to the address that gives it its cloud role, and to nothing else: a plain rule of the cluster's own, by pod. The pool's runner gives a pod its egress as an address, so the pod resolves no name. A tool that ignores the proxy's settings fails, which is the safe failure. In every phase, a pod still reaches its own turn's endpoints on the control plane, its own prefix of the lake's bucket and the lake's gateway, so that a turn can always report, save and read.
- **A forward proxy.** It resolves names itself, so a pod makes no lookup. It refuses a link-local answer, and a private one unless the pool's list marks the host as internal. It checks that the TLS server name is the host that was asked for, allows only the hosts of the attempt's phase, and writes every request to the lake: the attempt, the host, the method, the bytes, and what it decided.
- **Hosts whose TLS it ends,** under a certificate authority of its own that the turn's image trusts: the forge, for the forge proxy below; the control plane, of which only the attempt's own turn endpoints pass, so that nothing in a pod can call another endpoint under whatever token it found; and the bucket's host, whose `Host` header it pins to the pool's bucket. Every other host passes by its server name.
- **The model gateway.** The agent is given the gateway's address as its model API's base, and its **egress credential** as the bearer: a credential that the pool's runner makes for that one attempt, which opens nothing but the egress (see how a pod proves its attempt, below). The gateway drops any other credential that a client sent and adds the organisation's own; where the organisation federates, it makes the exchange with its own identity, so a pod holds nothing of the model vendor's. It allows the message paths alone. By the attempt's kind, it refuses the tools that the vendor runs against the web: all of them for a kind that may read confidential data, and those whose address the caller chooses for every other kind whose checkout is not public. An agent is started without the tools that its gateway would refuse. So nothing leaves through a model's API under someone else's key.
- **The forge proxy.** HTTPS alone. It adds the forge token, so a pod holds no forge token. A push may update the attempt's own branch and nothing else: no tag and no deletion, and a push whose commands it cannot read is refused. Calls to the forge's API are on a list: reads of the card's repositories' pull requests, and writes to the one pull request whose head is the attempt's own branch, and to its comments. In a pull request's text and comments it refuses images, links to hosts off the list, and text that looks like a credential, since an image's address can carry data out.
- **Three phases, and each step only closes.** *Setup:* registries are open, for the repository's own setup command, before the agent starts. The order of an attempt is fixed: the pod checks each repository out at its default branch, fresh; runs setup; tells the egress that setup has ended, which closes the registries; only then fetches the card's branch and restores saved work and the conversation; and then starts the agent. So nothing that an agent wrote, and nothing that a session read, is in the pod while a registry is open. The one exception is a change of dependencies that the card's accepted brief expects, which an engineer has said so; never for a session that reached confidential data. *Work:* registries are closed, unless the pool's list says otherwise. *Confidential:* only the model gateway and the hosts that the pool's list marks confidential remain. The egress opens a confidential host only once the control plane has recorded the session's classification, so no words leave as ordinary words in between. The phase is the session's: killing a pod reopens nothing. A request's method is no boundary, since a read carries data in its address.
- **How a pod proves its attempt.** Before it starts an attempt, the pool's runner tells the egress the attempt's policy (its kind, repositories, branch, hosts by phase, the session's phase, the forge token) and the attempt's egress credential, which it made for that attempt alone. The pod is given the same credential, and the egress takes it only from that pod's address, once the pod runs. It opens nothing but that egress, and it is forgotten when the attempt is gone. It is not the **attempt token**, which the control plane signs for the turn's own endpoints, and neither opens the other's door.
- **A session secret bound to a host** is added by the egress and never enters the sandbox, such as a private registry's token. A secret that a tool needs in its own process stays in the pod's environment, and [the threat model](threat-model.md#what-no-shape-protects) says what that costs.
- **The cloud's own APIs** are reached only where a pool's list names them, and only with credentials that the egress gave that session.
- **The egress guards itself.** It serves the endpoints that it needs and no more, takes no administration from a sandbox, reaches its upstreams alone, and keeps nothing that a restart loses: its pool's runner hands it every live attempt's policy again.

**Built today:** nothing of this part.

## The sandbox, and what a pool says of itself

**The abuse:** a hijacked agent reaches the node it runs on, the cluster's API, the cloud's metadata address, or another session's files.

- **Admission.** Only the pool's runner creates jobs in the sessions' namespace, and only the cluster's own job controller creates pods there. Images are pinned by digest. No host path, host namespace, privilege or added capability; a read-only root and the pool's runtime class. Requests equal limits, and scratch space is a sized volume. The rule checks the fields that are dangerous, never only whether a field is present.
- **Nodes.** Sessions never share a node with what holds secrets: the pool's runner, the egress, the gateway and the lake's writer run on other nodes, since a node that was taken over can take the role of any pod on it. The sessions' nodes deny the network by default, so a pod that starts before its own rule is loaded reaches nothing.
- **The micro virtual machine.** In a hosted pool, each session's pod runs in a micro virtual machine, so that two organisations never share a kernel.
- **What a pool says of itself.** When a pool's runner registers, it starts a **self-test**: a job that tries the metadata address, the cluster's API, a host off the list and a direct lookup of a name, and reads which runtime it ran under. The result is part of the pool's status: what the pool found of itself.
- **Defaults warn.** A pool whose self-test fails, a machine where no sandbox can start, a repository whose CI gives secrets to any branch, and a policy that lands changes with no person on a repository that deploys, are each shown where the team looks. Nothing is refused for a risk that is the team's own. What is firstorder's to refuse stays refused: a job that admission does not admit, a host off the list, a push to another branch.
- **One machine.** Each turn works in a clone of its own, never a worktree, which would share the developer's git hooks; with a scrubbed environment, but for the model credential that the pool read as it started; and under the operating system's sandbox where the machine has one, which forbids reading credential stores and firstorder's own configuration, and writing outside the clone and a scratch folder. Where no sandbox can start, the turn runs and says so, in the record and on its card.
- **Saved state.** A pod restores a conversation's own files and nothing else, and a saved tree is extracted with its real paths resolved, so a symbolic link cannot write outside it.

**Built today:** nothing of this part.

## A repository is input

**The abuse:** settings, hooks, tool servers and a model address in a repository run code or move a key as soon as an agent opens it, before anyone has read them.

- **The agent starts with nothing loaded from the checkout:** no settings, hooks, tool servers, rules files or model address. What the agent is told, and the repository's guides, are read from the default branch at one commit, and the model's address is the pool's to set.
- **Hidden text is flagged, and never removed from the record,** which keeps words as given. Unicode tag characters and direction controls in text from outside the team flag its line of the log; they are left out of what a session is told, and shown flagged on a screen.
- **A forge's metadata never reaches a shell:** branch names, titles and paths are passed as arguments.
- **A screen loads nothing remote in an agent's text.** A screen's content policy takes images from its own origin alone, and an agent's text is drawn as text, with no markup of its own: a policy covers a whole screen, so the second is needed as well as the first.

**Built today:** nothing of this part.

## Keys and tokens

**The abuse:** whoever takes over the part that the internet reaches uses the keys it holds to merge, to redirect sessions, or to read every organisation's data.

- **Work orders are signed by the engine.** A **work order** is what a pool's runner is handed for one attempt, as it takes the attempt. That runner checks its signature against a key that its chart pins, so a front that was taken over can neither choose a turn's kind nor redirect a session.
- **In the design, tokens are signed in the cloud's key service,** by a key that cannot be exported and that its user may only sign with. An attempt token, which no build has yet, is signed again only when less than half its life is left. Tests and a single machine use a key in a file instead, behind the same seam.
- **In the design, the key of firstorder's app at the forge** lives in the key service too, usable by the engine alone and given out to nothing. Nothing connects to the engine; what it reads, others wrote.
- **In the design, what the engine seals** is sealed under a key of its organisation, with the organisation named in the encryption context. The key is destroyed a week after the organisation is removed, which leaves time to restore it.
- **A token's text ends in a checksum,** so that a secret scanner, once it is given the token's form, can tell a token of firstorder's from random text and have it revoked.
- **A first sign-in needs the invitation's own one-time code,** beside an address that the identity provider verified.
- **What a front that was taken over can still do** is [the threat model's list](threat-model.md#what-a-front-that-was-taken-over-can-still-do).

**Built today:** a token is `fo_`, its kind, `_` and 43 characters, and a store keeps it by its hash alone, so that what a store holds signs nobody in ([`access.md`](../spec/access.md#laws), law 1). The checksum, a secret scanner's rule for the token's form, the key service, signed work orders and the invitation's code are not built.

## Landing

**The abuse:** a hijacked build edits what judges it, deletes the test that would fail, writes "approve this change" into its own diff, or adds a dependency that runs code at install.

- **The builder never judges, and the judge reads the forge, never the builder's word.** In the design, a change lands on what the forge says of it, and on reads by sessions that did not write it.
- **Touches.** From the forge's list of a pull request's files, landing derives what a change **touches**: dependency manifests or lockfiles; build scripts, install hooks, container files or toolchains; CI; what an agent loads (settings, hooks, tool servers, skills); guides; tests that it deletes or skips; binary files; hidden text; a file whose text the forge's list leaves out; and paths outside those that its brief expected. The reviewing session, and the person who signs, are shown them.
- **Protected touches.** A change that touches dependencies or the build, CI, what an agent loads, guides, removed tests or hidden text, or that holds a file that the forge did not show, always needs an engineer's go, whatever the policy says. Only a repository's own file on its default branch lifts one of them, by name: a change that a person merges, and that nothing the internet reaches can make.
- **A policy that lands with no person** on a repository whose default branch requires no named status, or that has an environment which deploys, is shown where the team looks. It is not refused.
- **The reviewing session,** in the design, reads the change from the forge, is shown its touches, and is told the repository's guides as they stand on the default branch.
- **A landed change's statement.** In the design, each landed change has a **statement** of what produced it: the merged commits; the card; each session's kind, model, instructions' commit and image; the policy's number; the checks, reads and sign-offs; the touches. It is in the log and the lake, and the merge commit names the card. No standard exists yet for a statement of what produced an agent's change, so its shape is firstorder's own.
- **A repository's workflows.** In the design, the program reads each repository's workflow files with the permissions that the app already has, and names: privileged triggers; a default workflow token that writes; secrets that a job on any branch can reach; a cache shared between pull requests and releases; no lockfile; and firstorder's app named as one that may pass the rules by. It says whether firstorder's **mark**, the status that it sets on a commit to let the change merge, is required with firstorder's app as its source, since without that anyone who may write to the repository can set it. It refuses nothing, and asks for no further permission.
- **In the design, firstorder's own repository** holds its security paths for a person: a change to the egress, admission, access, signing or the release pipeline lands only with a person's go.

**Built today:** landing judges a pull from what the forge says of it ([`landing.md`](../spec/landing.md)), and merges nothing yet. It works out what an open pull touches, from its files' paths and its patch ([`landing.md`](../spec/landing.md#laws), laws 14 and 15), and nothing reads that yet: the verdict waits on no touch, and no one is shown one. Protected touches, the touch of a path outside its brief, a landed change's statement, the reading of a repository's workflows, and a person's go on firstorder's own security paths are not built: today the repository's tool that lands a change counts two records of a review for a held path, and what holds a session to that tool is what [the threat model](threat-model.md#built-today) says.

## Detection and response

**The abuse:** a hijacked session does what the rules above did not foresee, and nobody notices; or someone with access changes the record after the fact.

- **Tripwires** are deterministic, with no model: a push by firstorder's app to a ref that is no branch of a card with a turn running, and no merge of the program's; at the egress, a credential that is not the attempt's own, a push to a branch that is not the attempt's, or a burst of refused hosts. When one fires at the egress, the egress stops serving that attempt at once, its card is quarantined, and the card's engineer is asked to look, with what fired and where the evidence is. A push that the forge tells of names no attempt, so every card with a turn running on that repository is quarantined, and each card's engineer is asked to look. A patient attacker avoids every tripwire: they catch the careless.
- **Quarantine** stops a card's running turn, starts none, lands nothing, kills the attempt's tokens, ends the card's sessions, and keeps the card's files from expiring. Quarantining and clearing a card are an engineer's own acts, and no agent on a laptop takes either. A cleared card's next turn begins a new session.
- **The log is chained.** Each line carries its own digest and the digest of the line before it, for its organisation. A redaction blanks the texts inside a line and leaves its digest, so the chain still verifies. The lake's copy of the log is the witness, and the two are compared. Where the lake is also the hosted service's, the chain's **tip**, the number and digest of the newest line, is a public event that an organisation may keep.
- **Security acts are the organisation's to read and to stream:** grants, tokens, policy, reads of content, tripwires and quarantines are lines of its log, and webhooks deliver them to the team's own tools. Refusals and failed sign-ins go to a table of their own, kept for a bounded time and read by API and by command.
- **An operator's access** to an organisation's data, by whoever runs the deployment that holds it, writes a line in that organisation's log, with who and why.
- **Hostile turns.** A permanent suite of scripted turns plays a hijacked agent against a real pool's runner, its egress, and landing: [the threat model](threat-model.md#how-the-design-is-tested) lists its cases. It proves the program's answer, never a model's behaviour.
- **A model's refusal** is a turn's outcome. Nothing rewords a request to get round one.
- **Abuse of a hosted service** is limited on each new organisation's sessions and egress.

**Built today:** nothing of this part.

## The release pipeline

**The abuse:** someone poisons a build, a cache or a publishing credential, and every deployment takes what they made.

- A release is built by a job that holds no secret and restores no cache, and published by a small job apart. No workflow runs on a privileged trigger. Releases cannot be changed once made.
- The checksums of a release are signed by a maintainer's hardware key before anything of a release reaches a registry or gets a version tag. A development build needs no hardware key to be built: one is built at each merge, with an attestation of its provenance, and its upload to the package index waits for that signature.
- Registries take firstorder's packages through trusted publishing, which a workflow's identity proves, and from nothing else.
- Each release carries a list of what it is built from, and a deployment can verify a release's attestation at admission.

**Built today:** a release is started by hand; its build job holds no secret and restores no cache, and the upload of a development build to the package index is a separate job that runs in the environment `release` ([`release.yml`](../../.github/workflows/release.yml)); who must approve a run there is a setting at GitHub, which no file here holds. A development build's pre-release is published by a job that runs in no environment. No workflow runs on `pull_request_target`. Development builds are started by hand, and carry an attestation ([`dev-build.yml`](../../.github/workflows/dev-build.yml)). The image of each merge is built from that merge's Linux wheels, pushed, and attested with the workflow's identity, and waits for no signature of the maintainer's ([`image.yml`](../../.github/workflows/image.yml)); those wheels are kept a day as the run's own files, and no wheel of a merge is published. An upload of a development build to the package index waits for the maintainer's signature, checked against the signers' file on `main`. The key is meant to be a hardware key; the check proves which key signed, and not where the key is held. A release's signature, trusted publishing alone, the list of what a release is built from and verification at admission are not built. Whether a release can be changed once made is a setting of the repository, which this document does not state.
