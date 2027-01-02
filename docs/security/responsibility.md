# Who secures what

Who secures what in each way of running firstorder, as the design divides it. firstorder has no release yet, and none of these shapes runs today: this document states what the design commits each side to. What a build has today of what it states is listed in the threat model, under [Built today](threat-model.md#built-today), and nothing else in this document is a control that a build has. [`threat-model.md`](threat-model.md) says what each shape is, and what a build does today.

## By shape

The **self-test** is a job that a pool's runner starts when it registers. It tries the cloud's metadata address, the cluster's API, a host off the pool's list and a direct lookup of a name, and reads which runtime it ran under. The result is part of the pool's status: what the pool found of itself.

| | Hosted | Your own pool | Self-hosted | One machine |
|---|---|---|---|---|
| **The sandbox's boundary** | the hosted service's: a micro virtual machine for every session, which admission requires | the team's cluster. firstorder's chart is hardened by default, and the pool's self-test says what it found | as with your own pool | the operating system's sandbox, where the machine has one, and a clone of its own for each turn |
| **The way out, and credentials** | the hosted service's: one egress for each organisation | the same egress, in the team's cluster. Its keys never reach the hosted service at rest | the same | none yet: the developer's own network |
| **Who can read code and transcripts at rest** | the hosted service can, and [the threat model](threat-model.md#hosted-what-the-service-reaches) says so | the hosted service holds no checkout and no transcript. It reads code through firstorder's app at the forge, and the record of work can quote code, as [the threat model](threat-model.md#your-own-pool-what-a-hosted-control-plane-reaches) says | nobody but the team | the developer |
| **Between organisations** | the hosted service's to prove: a test over every endpoint with another organisation's token, a pool for each organisation, and keys by organisation | one organisation for each pool. The control plane, the program that holds the record of work, is shared, and the hosted service's to prove: a test over every endpoint with another organisation's token, and keys by organisation | the team's own | none: one person |
| **What firstorder owes** | isolation between organisations, a line in an organisation's log for any access by the service's operator, whoever runs its deployment, and limits on abuse | secure defaults, the pool's self-test, patches and advisories | the same, and a kit to verify a release offline | to say plainly what it protects |

## What the team secures

In every shape but Hosted, the team runs the data plane, where its sessions do the work, and so secures what it runs:

- **its cluster and its cloud account:** the nodes, their patches, who may reach the cluster's API, and the network that the pool's chart asks for;
- **its access:** who may read the lake, who holds the pool's keys, and the roles that it grants a session's identity in its own systems;
- **its repositories' rules at the forge:** the rules that bind firstorder's app, and the secrets that its workflows give a branch, of which [`dev guards`](../spec/landing.md#laws) tells whose approval the default branch asks for, whether the account that asks may bypass its rules, and what the workflows give a branch or people from outside; it tells whether firstorder's app may only where the app's own token asks, and it mends nothing;
- **what it gives each kind of session:** model credentials, session secrets and grants, each a power that a hijacked session holds;
- **landing with no person:** a policy that lets a change land with no person's go is the team's own choice, and its own risk.

firstorder ships the code that it runs: it patches what it ships, publishes an advisory for each vulnerability ([`SECURITY.md`](../../SECURITY.md)), and says, through the pool's self-test and its reading of a repository's settings, what it finds weaker than the defaults. It warns, and refuses nothing for a risk that is the team's own. What is firstorder's to refuse stays refused: a job that admission does not admit, a host off the list, a push to another branch.

Self-hosted, the team is also the operator of its own cell, its one deployment of the control plane with its database, and secures the control plane: the database, the key service that holds the forge app's key, and the front's exposure to the internet.

On one machine, the developer secures the machine. A turn there runs as the developer, and the design narrows what it can reach without making it safe to run an agent's branch outside its sandbox.
