# The program runs in two planes, and a pool pulls work from the plane that keeps the record

Status: accepted

## Context

- **One process today.** `serve` answers the board's endpoints and runs the engine's loop beside them, in one process with one database: [`crates/hosts/firstorder/src/serve.rs`](../../crates/hosts/firstorder/src/serve.rs).
- **Nothing starts a turn yet.** Flow's engine decides when a card's turn begins, and its situation reads whether a slot is free (`slot_free`, in [`crates/contexts/flow/application/src/advance.rs`](../../crates/contexts/flow/application/src/advance.rs)). No code starts a turn's process anywhere.
- **What a team will not hand over.** The record of work is what a tracker has always held: briefs, comments, checks, who did what and when. The checkouts of code, the transcripts of agents and the credentials of a model are what a team keeps in its own account.
- **Where a turn runs is the team's.** A turn needs a cluster, a network that reaches the forge and the model, and credentials there. A program that started turns itself would need rights in every team's cluster, and a way into every team's network.

## Decision

- **Two planes, one program.** The **control plane** is `serve` and its Postgres. It keeps organisations, members, policy, the log, each turn as facts (who, when, how long, what it cost, how it ended), and the files that people attach to cards. It never holds a checkout, a transcript, a model credential, or a credential of the organisation's cloud. The **data plane** is the pools that run turns and the organisation's lake. It holds the checkouts, the transcripts and the model credentials, and it only calls out. Both planes are modes of one binary.
- **The control plane is two parts,** each with its own database role. The **front** answers requests. The **engine** advances cards and acts outside, and nothing reaches it. Only the engine holds the forge app's key, so the part that the internet reaches holds no key that can merge. With no part named, `serve` runs both in one process, as today.
- **Work is pulled.** The engine offers a turn, and a pool's runner claims it through four calls: register, claim, return and retire. A claim is a report, which the engine records as a line of the log. A pool has one active runner. A pool's slots are set on the pool itself, and a runner declares none.
- **A card waits to start until its first attempt is claimed.** Flow's `slot_free` becomes `claimed`. A turn's time limit counts from its first claim, never from its offer.
- **Two attempts of one turn never run at once, and that rests on no clock.** The next attempt is offered only once the one before is known to be gone: by its host's own report, by its runner's return, or by a call from its pool that no longer lists it.
- **A pool proves who it is by its workload's identity:** a token from its cluster's issuer, checked against that issuer's published keys. A host with no issuer gets a pool token, which is shown once.
- **An attempt holds one credential of the control plane's:** an attempt token for the control plane's own endpoints. It lives thirty minutes and is renewed with its host's reports, so it dies with its attempt. The engine signs each work order, and the runner checks it against a key that its pool's chart pins.

## Alternatives

- **The engine starts each turn's process itself,** in the team's cluster. Refused: the control plane would need rights in every team's cluster and a way into its network, and a hosted control plane would hold all of them.
- **One plane, with everything in the control plane.** Refused: checkouts, transcripts and model credentials would leave the team's account.
- **The control plane calls the runner,** by a webhook into the team's network. Refused: the data plane would have to answer calls from outside. Pulling needs only outbound HTTPS.
- **A claim that holds for as long as a clock says.** Refused: where clocks or networks disagree, two attempts of one turn would work on one card at once.
- **A secret shared between each pool and the control plane.** Refused: it would pass through whatever configures the pool, and live there.
- **One process for the front and the engine in every deployment.** Refused for deployments: what the internet reaches would hold the key that merges. Kept on one machine.

## Consequences

- A front that was taken over can still forge what a person says, and choose what it tells a runner, up to what the engine's signed work order allows. A control plane that was taken over briefs every turn, so it could tell an agent what to do. The line between the planes protects what is kept at home, at rest and in bulk. It is no wall against a control plane turned hostile.
- A turn's host that cannot reach the control plane stops by itself, before its claim lapses.
- A team can always stop everything on its own side, whatever the control plane says, by scaling its runner to nothing.
- Not built yet. The change that brings the pool's calls writes offers, claims and attempts into flow's page ([`docs/spec/flow.md`](../spec/flow.md)), and the two parts into the hub of the command line ([`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md)). Each points here.
