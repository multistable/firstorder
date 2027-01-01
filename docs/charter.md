# The charter

What firstorder is for, the ten principles that every decision about it is held to, what it is not, and what it commits to.

**In a line:** the factory runs itself, and you decide where it goes.

## Mission

**firstorder turns what a system developer intends into change that is merged, deployed and proven, at the volume agents make possible, while the developer stays in control of what is being built.**

## Vision

Software will be built the way anything serious is built at volume: by a production system. A plan that changes as the team learns. Stations that are measured. Limits on work in process. And an engineer at the controls, who sees every part of it and re-aims it while it runs. That is steered autonomy, and it is the first of firstorder's principles. Source code is that system's output: produced in volume, accepted on evidence, read where it matters. firstorder is that system as open-source software, with the record of work and its data in the hands of the team that owns them.

### The name

A first-order system answers a change of its setpoint by converging on the new value without overshoot, at a rate set by what is left to do. That is the behaviour firstorder is designed for: a factory that converges on what its developer wants, and that can be given a new aim at any moment. firstorder speaks in that vocabulary where it is exact (aim, loop, constraint, steer), and in plain words everywhere else.

## A production system

This section describes the design. firstorder is not ready for use, and little of it is built; each principle below says what holds it today.

```
                      ┌────────────── the developer: sees, decides, re-aims ──────────────┐
                      ▼                                                                    │
  aim ──► [ plan ] ──► cards ──► investigate ─► build ─► verify ─► land ─► deploy ─► judge ─┴─► running change
            ▲   pieces, in order        │          │        │         │        │         │
            │                           └──────────┴────────┴─────────┴────────┴─────────┘
            └──── what each landed card taught ◄──── telemetry from every station ──► the lake
```

- **Stations** do work: investigate, plan, build, verify, land, deploy, judge. Agents staff most of them; people staff the ones where a decision is theirs.
- **Buffers** are where work waits: for a slot, for CI, for a review, for a person, for the merge. Waiting is recorded in the log, with its time, and is never a hidden state.
- **The constraint** is the station where most work waits. In a factory of agents it is rarely building. The first thing firstorder is designed to report is where the constraint is today.

| Part | What it is | Who works it | Where work waits there |
|---|---|---|---|
| **aim** | what the developer wants to be true: a project's aim, or one request. Requests also arrive through a board's ways in | a person, or a way in | — |
| **plan** | a project's living plan: its pieces in order, its milestones, and what will be proven | a person, or a planning session | for its acceptance |
| **cards** | units of work: a plan's pieces as they are cut, and single requests, which enter here | the program cuts them; triage qualifies them | intake; waiting for a yes; waiting to start |
| **investigate** | qualifies a request and answers questions: looks for the same request, reproduces, asks once, writes the brief | an investigating session | a slot; an answer |
| **build** | makes the change, and proves it | a building session | a slot; a person's answer |
| **verify** | CI, the acceptance criteria, an independent review, a trial | the repository's CI; a reviewing session; a person | CI; a review; a sign-off |
| **land** | merges, repository by repository, in their order | the program; a person where a path says so | the forge's word; whoever must merge |
| **deploy** | the change reaches an environment | the team's own pipeline, which firstorder is designed to observe and never to drive | the deployment |
| **judge** | whether it is right where it runs: a trial, production's word | whoever answers for the outcome, or the reporter; an investigating session | a person's word |
| **the arrow back** | what each landed card taught, which the plan's next revision takes in | the planner | — |
| **the arrow to the lake** | telemetry from every station | the lake's writer | — |
| **the bar above** | the developer, who sees every station, decides wherever the system asks, and re-aims any part | the developer | their own list of questions |

A **project** is a body of work with an aim, a living plan, decisions, milestones and someone who answers for its outcome. A **card** is one outcome with one definition of done; it is the unit of flow. A session is one agent's context, and always works on exactly one card.

## Ten principles

Each principle is a sentence that firstorder states in public, with what it rules out and what holds it. A feature that breaks one is refused, or the principle is changed in the open. "Held today by" names what the code does now. "Held by design" names what is designed and not built yet: firstorder is not ready for use, and most of what holds the principles is still to come.

### 1. Steered autonomy

The factory runs by itself, and its developer stays as close to the work as before, in a different way: they decide what it aims at, see any part of it, and re-aim it while it runs. More autonomy is not less involvement; it is involvement of another kind.

- **It rules out** a run that cannot be inspected or stopped; a decision taken with no record; a state that the developer cannot read.
- **Held today by** a log of every event on a card, each with who acted; the board's commands `comment`, by which anyone comments on a card, `take`, by which an engineer takes one, and `pause` and `resume`, by which an engineer, or an agent on their laptop, stops a card's work and lets it go on.
- **Held by design, not built yet:** every act a logged command with its actor; a pause of a project, and of the whole organisation; nothing on a screen that a command cannot do.

### 2. The plan is alive

A project is planned, built, deployed and planned again in one run, and unfinished work is deployed where it can be judged.

- **It rules out** a specification frozen up front; a long-lived branch; a reveal at the end.
- **Held today by** nothing yet.
- **Held by design, not built yet:** revisions of a plan, each accepted; every card landing on the default branch; environments as checks.

### 3. Evidence, not volume

A change is accepted on what was proven of it, by someone other than its builder.

- **It rules out** counting pull requests as success; an agent that approves or merges its own work; a builder who can edit its judge.
- **Held today by** the board's rules: a turn may accept a card, or waive a check, only where it cites an engineer's own words; and nobody waives CI, a sign-off or an approval, which the code lists as never waived.
- **Held by design, not built yet:** checks that someone answers for; reviews by a separate session; a status on the commit that only the program sets, without which nothing merges; acceptance scenarios that a build cannot see.

### 4. Design for flow

Throughput is set by the constraint, which is people's attention, verification and landing. The system shows where work waits, and spends a person's attention only where it changes the outcome.

- **It rules out** adding agents to go faster; queues that nobody sees; approval prompts as the means of control.
- **Held today by** a card's state, which is one of a set that the program knows, and the time that every line of the log carries.
- **Held by design, not built yet:** a clock on every state that a card passes through; slots for each kind of session, and milestones in each plan; questions to a person that carry a recommendation; sign-off by path; a model of capacity that sets how much work is in process.

### 5. Everything is measured, and the data is yours

Every station writes telemetry. Transcripts and tables live in the organisation's own lake, described and open to SQL.

- **It rules out** dashboards with no data behind them that a team can reach; transcripts held by a vendor; a number with no definition.
- **Held today by** nothing yet.
- **Held by design, not built yet:** a writer that keeps the organisation's lake; a datasheet for every table and metric; SQL over the lake from the command line.

### 6. Agents are the first users

Every surface is a command with one envelope, that describes itself, bounds its output and is safe to repeat. A person's own agent can do all that they can but one thing: say yes in their place. It brings them each yes, and they give it with one press.

- **It rules out** a feature that only a screen has; free-form output; a read with no limit.
- **Held today by** one list of commands, and a census that holds each command to what every command owes; one envelope for every answer; a command that describes the program; a key with each command to the board, so that the command sent again is answered as it was the first time and writes nothing; contracts published from the program's own types.
- **Held by design, not built yet:** a user interface built on the public client alone, in which a person gives a yes with one press; a person's own agent doing each act of theirs that is no yes, where some are kept for a person today, a decline and a quarantine among them.

### 7. One record, owned

firstorder's log is the record of work. Chats, trackers and error trackers (Slack, Linear and Sentry first) are providers behind desks, the places outside firstorder where people meet the work: views and conversations kept in step with it.

- **It rules out** two sources of truth; a rule that lives in a tracker.
- **Held today by** the store's rules: a card is what its log says, and the log is written by commands alone.
- **Held by design, not built yet:** providers that act through the board's commands alone, and own no table.

### 8. Structure before vigilance

What must not happen is made impossible by rights and types, not caught by a reviewer.

- **It rules out** per-action approval as the main control; a check that a pull request can weaken for itself.
- **Held today by** kinds of session, each with what it may read and do; the board's table of who may send each command.
- **Held by design, not built yet:** a token for each attempt; a merge status that only the program sets; a repository's rules read from its default branch.

### 9. The cloud runs the open source

Everything of firstorder's own in the path of a request or a turn is public under one open-source licence, which today is Apache-2.0. Any hosted service that the maintainers run is a deployment of the public release and nothing else, and the maintainers use it under the rules that every customer has. There is no enterprise edition, no private overlay and no setting for one organisation.

- **It rules out** an enterprise edition; a private overlay; a setting for one organisation.
- **Held today by** the Apache-2.0 licence that firstorder's own files carry, as each file's licence line or `REUSE.toml` states.
- **Held by design, not built yet:** release images pinned by digest, with attestations that name a commit of the public default branch.

### 10. Simple to meet, deep to master

Language is the design: one word for one concept on every face. A first success needs only a request, because everything else has a default or is found out. Depth is one step away and never in the way. A mechanism, an option or a word is added only if it removes more than it adds.

- **It rules out** a second name for a thing; a setting where a default or a derivation would do; an input that the program could find out itself; a limit for what has not happened; two copies of a fact kept in step where one could go.
- **Held today by** the map of contexts and the table of words whose meaning changes between them; the rule that a fact has one home and every other place points at it, which review holds.
- **Held by design, not built yet:** a question that every review asks: which two copies does this change keep in step, and can one of them go? A test of the first run, and budgets on what a first run asks.

## What firstorder is not

- **Not a coding agent, a model, an editor or a sandbox vendor.** It is designed to run the agents that others make, behind one contract; Claude's first.
- **Not a tracker.** It is designed to hold what a factory needs of one, and to mirror the rest to the tracker that a team already has.
- **Not for building a quick app.** Its users run platforms with several repositories, infrastructure as code, environments, and people who must sign off.
- **Not specification as source.** A plan is short, revised and proven on a pilot. It is not a pile of documents to review in place of code.
- **Not a general workflow engine.** Its engine knows cards, turns and landing, and nothing else.
- **Not mandatory for a team's other work.** A person may hold any card and land a change by hand, and no part of a team's own delivery pipeline is replaced.
- **Not a collector.** firstorder gathers nothing from anyone's install or organisation.

It also declines:

- **Counting pull requests.** Volume is not success; what was proven of a change is.
- **Dropping review altogether.** firstorder is designed to keep a person's sign-off where a path is sensitive.
- **Depending on a layer between the agents and the cluster.** firstorder is designed to depend on the agents' own kits and on Kubernetes, and on nothing in between.

## What firstorder commits to

These are promises of the design, and each holds from the first release that brings what it is about.

- **Open source, all of it.** Every line of firstorder's own code in the path of a request or a turn is public under one open-source licence, which today is Apache-2.0: the server, the separation of organisations, quotas, sign-in, the runner, the isolation of a turn, migrations, the images and charts, and the tests that gate a release. There is no enterprise edition and no second licence of firstorder's own, and firstorder stays under an open-source licence, as [`GOVERNANCE.md`](../GOVERNANCE.md#firstorder-stays-open-source) commits. What a release carries of other authors keeps its authors' licences.
- **The name means what it says.** Anyone may say that what they run is firstorder when it is, and nobody but the holder of the name may name a hosted service after it: [`TRADEMARKS.md`](../TRADEMARKS.md).
- **The data is the team's.** Transcripts and the lake stay in the organisation's own storage, open to its own SQL, and the record of work can be exported at any time.
- **Security in the open.** Keeping the isolation code public is the security argument, not a liability. [`SECURITY.md`](../SECURITY.md) says how to report a vulnerability.

## How it is decided

[`GOVERNANCE.md`](../GOVERNANCE.md) says who decides and how to propose a change. A decision that a reader will ask "why" about gets a record in [`decisions/`](decisions/README.md).
