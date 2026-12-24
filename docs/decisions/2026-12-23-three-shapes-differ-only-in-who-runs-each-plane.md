# firstorder runs in three shapes, which differ only in who runs each plane

Status: accepted

## Context

- [`2026-12-23-two-planes-and-work-pulled-by-a-pool.md`](2026-12-23-two-planes-and-work-pulled-by-a-pool.md) splits the program into a control plane, which keeps the record, and a data plane, which runs turns and holds the lake.
- Teams differ in what they can run, and in what may leave their account. One team wants no cloud account for this at all. Another must keep its code, its transcripts and its model credentials at home, or its turns must reach private systems. A third runs everything itself.
- The program is published whole, under the licence in [`LICENSE`](../../LICENSE). A deployment of it that served other teams could change the product only through code that is not published.

## Decision

There are three shapes. They differ only in who runs each plane:

| Shape | The control plane | Turns run in | The lake is in |
|---|---|---|---|
| **Hosted** | an operator's | a managed pool that the operator runs for the organisation | the operator's account, in a bucket of the organisation's own |
| **Your own pool** | an operator's | the team's own cloud account | the team's own cloud account |
| **Self-hosted** | the team's | the team's | the team's |

A fourth way runs the whole program on one machine, for a first try and for the tests.

- **The line between the planes is the same in every shape,** so a team moves from one to another with no change to the product. An organisation moves between control planes by export and import.
- **Any hosted service that the maintainers run is a deployment of the public release and nothing else, and the maintainers use it under the rules that every customer has. There is no enterprise edition, no private overlay and no setting for one organisation.**
- **A managed pool is a pool, and it is one organisation's.** It is the public pool's chart and the public images, with the same calls and the same profile of isolation. Each organisation's managed pool has its own namespace, runner, egress, lake writer and gateway, each with rights in that namespace alone and with that organisation's secrets alone. Nothing that holds a secret or a right is shared between two organisations.
- **Before an operator runs managed pools for a second organisation on the same compute,** every pod that runs a turn runs in a micro virtual machine of its own, so that two organisations never share a kernel. What holds an organisation's secrets runs on nodes of that organisation's own. Each organisation's lake has its own bucket and key, and session compute is metered by organisation.

## Alternatives

- **A hosted control plane only, with every pool in the team's own account.** Refused: a team with no cloud account could not start, and the hosted control plane would still be a second product to describe.
- **A hosted edition with features of its own.** Refused: a hosted deployment that differs from the public release cannot truthfully say that it runs it, and a self-hosting team would get a lesser product.
- **One pool shared between organisations.** Refused: a pool's runner, egress and writer hold an organisation's secrets, and a shared one would hold several.

## Consequences

- In the Hosted shape the operator can reach each running turn's checkout, the organisation's transcripts, and the model credentials that its egress holds. A team that will not accept this takes its own pool, or hosts everything.
- A feature exists in every shape or in none. Where a shape cannot offer what another does, the reason is who runs a plane, never what the code holds.
- Not built yet. The change that brings the managed pool writes its rules into the hub of the pool's crate, and points here. Each shape's trust is stated in the program's threat model, [`docs/security/threat-model.md`](../security/threat-model.md).
