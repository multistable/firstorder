# Everything an organisation configures is an object of one API with one shape, and a screen, the command line and an infrastructure-as-code provider are three clients of it

Status: accepted

## Context

- **What the program answers today.** Three endpoints of the board's page, [`docs/spec/board.md`](../spec/board.md): `POST /v1/cards` creates a card, `POST /v1/cards/{card}/{command}` sends it a command, and `GET /v1/cards/{card}` reads one. Each answers the envelope that every command answers. The command line is a client of the same language, and [`crates/cli/client/`](../../crates/cli/client/AGENTS.md) is its typed client.
- **Where the shapes come from.** The types of `wire` are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them, never by hand: [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md).
- **How an install is configured today.** By a folder of files, the policy, which `policy check` judges as one value, and the number of the policy that judged it is kept on each line of the log.
- **A person's front end is a client of the published language,** and no crate draws a screen: [`2026-12-19-the-map-has-no-row-of-pages.md`](2026-12-19-the-map-has-no-row-of-pages.md).
- **Teams manage their infrastructure as code,** with Terraform the first such tool. A provider for one is only as good as the API under it. Its common failures are decided on the server: several writers of one object with no owner, a credential kept in the tool's state, and an API that does not say which of its fields the client may set.
- **Agents are the first callers.** An agent works through commands, and cannot use a step that only a screen offers.

## Decision

- **Everything that an organisation configures is an object of one API,** with one shape:
  - its address is `/v1/orgs/{org}/{collection}/{id}`;
  - its id is chosen by the client, a slug that never changes, so that a declarative client knows the name before it creates; a second create answers `already_exists`;
  - every answer carries an `etag`, and a write sends the one it read and is refused `stale` on a mismatch;
  - its methods are get, list, put (create or replace), patch (with a mask of fields) and delete, and `validate_only` judges a write and changes nothing;
  - each field of its schema says whether it is read-only, write-only or fixed at creation, and whether the server gives its default;
  - a `get` gives, beside what was written, each value in force that was left out, and where it came from;
  - `managed_by` names who manages it. An object made by hand has none; the first manager that writes it takes it; any other manager's write is refused; and its manager hands it over by writing the field.
- **A screen, the command line and the provider are three clients of that API, and none has a door that the others lack.** A feature exists when its command does. The order of building anything is fixed: the endpoint and its contract, then the command, then a line in a skill where an agent must be taught it, then the screen. Every step of running an organisation can be done by command; the only steps in a browser are those that an outside system puts there, and each is named as such: a person's sign-in and a consent to install an app.
- **The policy stays one value with a number.** Boards, roles, tags, kinds, classes, limits, repositories, channels and settings are views into it. A write to one of them makes the next number of the whole, judged whole. A folder is applied in one unit, through one endpoint, and removes only what its manager manages. A context's own records (members, grants, tokens, pools, webhooks) are no part of the policy, and a write to one makes no number of it.
- **Machines prove themselves.** CI and the provider sign in as an automation of the organisation, by a workload's identity where their host has an issuer and by a token otherwise. An automation may do what its grants give, and a list of collections on its object narrows that.
- **The provider is written in Go,** on the tool's own plugin framework, in a repository of its own. Its client is generated from the contracts and its resources are written by hand. It keeps no secret in the tool's state: a secret is made by the server and shown once, a pool is trusted by its cloud identity, and a token that the tool must give is a write-only argument. A resource that takes a folder whole lets a large change of policy be one unit.
- **Three clients, from one source.** The contracts are generated from the types of `wire`: a schema for every object, command and line, the endpoints, the catalogue of public events, the permissions and one registry of refusal codes. A Rust client, a Python client and a TypeScript client are generated from them, released with the server at its version, and tested against the built server on a real store. A client is the API and nothing more: no retry of its own, no cache, no rule that the server lacks. It adds three helpers: paging, reading a stream with resume, and checking a webhook's signature.
- **An object can become a cluster's custom resource with nothing lost, and none is built.** Each collection declares a kind, and the API's version, `v1`, is one for every kind. An object has `spec`, which is its maker's, and `status`, which is the server's alone. Its `status.conditions` say what it waits on or fails at. Its `generation` rises on a write to `spec`, and `status.observed` says which generation the server last acted on. An object with effects outside is removed in two steps. An object names another by its id and holds no copy of it. A controller in a team's cluster would be one more client and one more manager. Cards, asks, turns, the log and transcripts never become custom resources: they are the record of work, large and often changed.

## Alternatives

- **The folder as the only face.** Refused: a screen and the provider could not write one object, and a folder in a repository would be one more writer with no owner.
- **A screen, or the provider, with endpoints of its own.** Refused: what one client could do and another could not would be a second product to keep, and an agent could not reach it.
- **Ids made by the server.** Refused: a declarative client must know an object's name before it creates it, and could not tell a second create from the first.
- **A provider generated from the API.** Refused: it knows only what the schema says, and a provider that matches the API's shape and not the tool's needs shows a change on every plan. Its client is generated, and its resources are written to the tool's needs.
- **The provider in Rust.** Refused: the tool's own plugin framework, which carries its newest features, is Go's.
- **Hand-written clients, or one client in each language with rules of its own.** Refused: they would drift from the server, and a rule that one client keeps and the server lacks is a rule that a caller of another client escapes.
- **Custom resources and a controller now.** Refused: nobody has asked. The conventions above cost a few fields, and keep that door open.

## Consequences

- Every new collection brings its endpoints, its contract and its commands before any screen can show it, and a screen whose command is missing is refused at review.
- No field of an object is named `provider`, `connection`, `count`, `for_each`, `depends_on` or `lifecycle`, which the tool reserves in a resource.
- A change of policy by single objects passes through one live state for each write. A team that needs one change in one unit applies a folder.
- The policy as a folder, `policy check`, the three card endpoints, the contracts, a typed Rust client written by hand over the types of `wire`, the shape of an object, with a board as its first collection, as types of `wire` that the contracts publish, and the TypeScript client's types, generated from the contracts, are built. Not built yet: the organisation's address, the endpoints of a collection, the other collections, automations, the provider, the Python client, the TypeScript client's calls, a generated Rust client, the clients' helpers, and the generated endpoints' contract. The shape of an object is stated in the hub of [`crates/wire/`](../../crates/wire/AGENTS.md). The change that brings each collection's endpoints writes its rules into the page of the context that owns it, and the change that brings each command writes its rules into the hub of [`crates/cli/cli/`](../../crates/cli/cli/AGENTS.md). Each points here.
