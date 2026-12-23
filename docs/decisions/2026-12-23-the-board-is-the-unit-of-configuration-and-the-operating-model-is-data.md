# The board is the unit of configuration, with no level beside it, and a team's way of working is data on it

Status: accepted

## Context

- **What a board holds today.** A card's key is its board's prefix and a number. A board has columns, each with a role from a set that the program knows, and the policy says which moves agents, people and the program may make between those roles: [`docs/spec/board.md`](../spec/board.md), and the policy's boards in [`crates/wire/src/policy/boards.rs`](../../crates/wire/src/policy/boards.rs).
- **What a team's process is made of today.** A tag's effects hold a card's turns, writes or landing, or route it to a lead ([`crates/wire/src/policy/tags.rs`](../../crates/wire/src/policy/tags.rs)). An ask names its need, from a set that may grow: a decision of the product, a fact that only a person has, access that the agent lacks, and others ([`crates/wire/src/board/ask.rs`](../../crates/wire/src/board/ask.rs)). A card's engineer is chosen by a round robin among the engineers present (law 6 of the board's page).
- **The program will serve organisations, teams and outside channels.** Each team needs its own people, its own ways in, its own flow, its own repositories, its own capacity and its own money, under one organisation whose data is one.
- **Teams arrange their work differently.** One wants an engineer to accept every request and sign off every change. Another wants a product owner's yes before work starts, a security team's go before anything tagged for authentication, or a trial by the reporter before a merge. Enumerating such arrangements in the code would never end.

## Decision

- **The board is the one unit of configuration below the organisation.** A board scopes names (its cards' keys), people (roles granted on it), demand (its channels), flow (its columns, types and moves), reach (the repositories its cards may touch), capacity (the pool its turns go to), money (a budget a month) and visibility (open to the organisation, or to those granted on it).
- **A board scopes no data.** The log, the feed and the lake are the organisation's. A line and a row carry their board, and a reader is shown the boards that they may read. Repositories, pools, installations and members are the organisation's, and a board refers to them.
- **Every organisation is born with one board,** so a newcomer never meets the idea until a second flow, a second group of people or a second budget calls for one.
- **There is no namespace and no other level beside the board.** A grouping above boards is added when a team with many boards asks, as inheritance alone. Every scoped record already carries its board, so nothing moves when it comes.
- **A team's way of working is data.** It is said with five primitives, and no arrangement is built into the program: **states** (a board's columns, each with a role), **moves** (who may take a card from where to where), **requirements** (what must hold before a stage, and who can make it hold: a tag's requirement, a sign-off by class, an extension's check), **asks** (who is called, about what, with which options) and **assignment** (who becomes a card's owner and its engineer).
- **An ask goes to whoever answers for what it needs:** a decision of the product to the card's owner; a fact of the request to its reporter; access, friction and risk to its engineer. The table is the policy's, and an ask may name its addressee outright.
- **The default policy and three other arrangements are kept as fixtures,** and each is to take a card from request to done in the board's scenarios. An arrangement that needs a sixth primitive is a finding against the model, not a new setting.

## Alternatives

- **A namespace above or beside the board,** as a unit of its own. Refused: two concepts before a second need. A grouping above boards can be added later without moving any data.
- **A board that holds its own data,** a log and a lake for each. Refused: what an organisation measures and reads crosses its boards, and a project's pieces and their reads would be split.
- **Named workflows in the code,** one for each arrangement that teams use. Refused: the list never ends, and each new one would be a release of the program.
- **A process language,** in which a team writes its own rules. Refused: the five primitives say every arrangement that was tried, and a language would be a second way to say them.

## Consequences

- A team that wants a second flow makes a second board. Data stays one, so a report across boards needs no join of two stores.
- Once the fixtures exist, a change to the board's laws is held to every arrangement at once.
- Not built yet: the board's scopes beyond names and flow, the five primitives as one model, the requirement of a sign-off by class, the assignment of an owner, the ask's routing by need, and the fixtures of the four arrangements. The change that brings each writes it into the board's page ([`docs/spec/board.md`](../spec/board.md)), and points here.
