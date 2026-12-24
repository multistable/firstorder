# The program runs in two planes, and a pool pulls work from the plane that keeps the record

Status: accepted

## Context

- **One process today.** `serve` answers the board's endpoints and runs the engine's loop beside them, in one process with one database: [`crates/hosts/firstorder/src/serve.rs`](../../crates/hosts/firstorder/src/serve.rs).
- **Nothing starts a turn yet.** Flow's engine decides when a card's turn begins, and its situation reads whether a slot is free (`slot_free`, in [`crates/contexts/flow/application/src/advance.rs`](../../crates/contexts/flow/application/src/advance.rs)). No code starts a turn's process anywhere.
- **What a team will not hand over.** The record of work is what a tracker has always held: briefs, comments, checks, who did what and when. The checkouts of code, the transcripts of agents and the credentials of a model are what a team keeps apart from that record: in its own account, or in one that an operator runs for that team alone.
- **Where a turn runs is a team's own account, or one that an operator runs for it:** [`2026-12-23-three-shapes-differ-only-in-who-runs-each-plane.md`](2026-12-23-three-shapes-differ-only-in-who-runs-each-plane.md). A turn needs a cluster, a network that reaches the forge and the model, and credentials there. A program that started turns itself would need rights in every such cluster, and a way into every such network.

## Decision

- **Two planes, one program.** The **control plane** is `serve` and its Postgres. It keeps organisations and the members of each, policy, the log, each turn as facts (who, when, how long, what it cost, how it ended), and the files that people attach to cards. It never holds a checkout, a transcript, a model credential, or a credential of the organisation's cloud. The **data plane** is the pools that run turns and the organisation's lake. It holds the checkouts, the transcripts and the model credentials. It calls out, to the control plane, the forge and the model, and only two things in it answer: the lake's gateway, which people's browsers reach, and, in a managed pool, the organisation's egress, at the one door by which the organisation gives its keys. Both planes are modes of one binary.
- **The control plane is two parts,** each with its own database role. The **front** answers requests. The **engine** advances cards and acts outside, and nothing reaches it. Only the engine holds the forge app's key, so the part that the internet reaches holds no key that can merge. With no part named, `serve` runs both in one process, as today.
- **Work is pulled.** The engine offers each attempt of a turn, and a pool's runner claims it through four calls: register; claim; return, which hands an attempt back; and retire, by which a pool's runner stops claiming, and which retires no run. A claim is no command: the engine records it as a line of the log. A pool has one active runner. A pool's slots are set on the pool itself, and its runner declares none.
- **A card waits to start until its first attempt is claimed.** Flow's `slot_free` becomes `claimed`, a rename that is decided and not built. A turn's time limit counts from its first claim, never from an offer (of an attempt).
- **Two attempts of one turn never run at once, and that rests on no clock.** The next attempt is offered only once the one before is known to be gone: by its host's own report, by the return of its pool's runner, or by a call from its pool that no longer lists it.
- **Times bound the clean-up, and decide nothing else.** A claim lapses when neither its pool's calls nor its host's reports have been heard for fifteen minutes, and a turn's host that cannot reach the control plane stops itself sooner, after ten. A lapse alone offers no next attempt: that still waits until the one before is known to be gone.
- **A pool proves who it is by its workload's identity:** a token from its cluster's issuer, checked against that issuer's published keys. A host with no issuer gets a pool token, which is shown once.
- **An attempt holds one credential of the control plane's:** an attempt token for the control plane's own endpoints. It lives thirty minutes and is renewed with its host's reports, so it dies with its attempt. The engine signs each work order, and the pool's runner checks it against a key that its pool's chart pins.

## Alternatives

- **The engine starts each turn's process itself,** in the team's cluster. Refused: the control plane would need rights in every team's cluster and a way into its network, and a hosted control plane would hold all of them.
- **One plane, with everything in the control plane.** Refused: checkouts, transcripts and model credentials would sit beside the record, wherever the control plane runs.
- **The control plane calls a pool's runner,** by a webhook into the network where the pool runs. Refused: every pool would have to answer calls from outside. Pulling needs only outbound HTTPS.
- **Offering the next attempt once a claim's time runs out.** Refused: where clocks or networks disagree, two attempts of one turn would work on one card at once.
- **A secret shared between each pool and the control plane.** Refused: it would pass through whatever configures the pool, and live there.
- **One process for the front and the engine in every deployment.** Refused for deployments: what the internet reaches would hold the key that merges. Kept on one machine.

## Consequences

- A front that was taken over can still forge what a person says, and choose what it tells a pool's runner, up to what the engine's signed work order allows. A control plane that was taken over briefs every turn, so it could tell an agent what to do. The line between the planes protects what is kept at home, at rest and in bulk. It is no wall against a control plane turned hostile.
- A team that runs its own pool can always stop everything on its side, whatever the control plane says, by scaling its pool's runner to nothing.
- Built: where an attempt is and how what the program learns of it moves it, so that two attempts of one turn never run at once, a claim's lapse, and a turn's limit counted from its first claim, as rules of flow's domain that flow's page states ([`docs/spec/flow.md`](../spec/flow.md), laws 20 to 22). Not built yet: the rest. The change that brings the pool's calls writes them into flow's page, and the two parts into the hub of the command line ([`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md)). Each points here.
