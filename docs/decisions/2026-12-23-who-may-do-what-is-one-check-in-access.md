# Who may do what is one check in `access`, over published permissions, roles that grants give at the organisation or at a board, and a person's relations to a card

Status: accepted

## Context

- **What access holds today.** Who is asking (actors, tokens, the caller) and a person's role, one of four: an owner's, an engineer's, a reporter's or a guest's. A person's role is the one that the policy in force gives their address, read at each request: access's law 7, in [`docs/spec/access.md`](../spec/access.md), and `Role`, in [`crates/wire/src/access.rs`](../../crates/wire/src/access.rs). The role is the install's: a person is an engineer on every board or on none.
- **How a command is judged today.** The board's command table says which callers may send each command, and a person counts as an engineer where they are an engineer or an owner: [`docs/spec/board.md`](../spec/board.md). A laptop's session has its person's rights, but where the table says so.
- **What the word owner comes to mean.** A card and a project gain an owner, who answers for what is wanted, beside the engineer, who answers for how. The install's role of the same name would be a second sense of one word.
- **What teams need.** An organisation with several boards gives different people different rights on each, has machines that configure it, and wants a reason for every refusal.
- **Access control is commonly modelled in four parts:** a principal is given a role at a scope; a role is a named set of permissions; a person's relations to one piece of work are data and not roles; and a credential can only narrow what its principal may do.

## Decision

- **One context, `access`, holds who a caller is and what they may do:** members, credentials, sign-in and identities at providers, and permissions, roles, grants and the check. They stay together because the rule that a credential never exceeds its grants would otherwise be split across a boundary.
- **A permission is one thing that may be done, named once,** as `noun.verb`: `card.accept`, `transcript.read`, `channel.manage`. The list is fixed in the code and published in `contracts/`, and each context declares its own. Every endpoint and every command names exactly one. A permission may be marked `personal` (only a person's own act may use it), `configuration` (it changes the organisation's configuration) or `by_relation` (a relation to the resource may give it, or must).
- **A role is a named set of permissions,** and data of the organisation's policy. The program carries the defaults, and only an admin writes others, so that nobody widens a role that they were given:

  | At | Role | May |
  |---|---|---|
  | the organisation | `admin` | everything of the organisation: its settings, pools, repositories, installations, roles and grants, its pause and its brake |
  | the organisation | `member` | be granted roles on boards, and read the boards that are open to the organisation |
  | a board | `maintainer` | the board's own object, its channels, its webhooks and its grants, and all that an engineer may |
  | a board | `engineer` | every act on a card, the personal ones included, and its transcripts and private words |
  | a board | `reporter` | create, comment, answer what is put to them; own a card |
  | a board | `viewer` | read |
  | a board | `guest` | what a reporter may, on their own cards alone, where a desk admits guests |

  A board's role that is granted at the organisation holds on every board, so that a small team needs three grants.
- **A grant gives a role to a member, an automation or an extension,** at the organisation or at one board. It is an event of the log, revoked and never deleted. Nobody gives a grant where they may not give one, or of a role that holds a permission which they lack there.
- **A relation is who a person is to one card:** its owner, engineer, reporter or holder, and, for one ask, its addressee. Relations are the card's own data, which the board hands to the check (of a permission) through a port, and a published table says what each gives. A relation counts while its person holds some grant on the card's board. A change's sign-off is given by relation alone, to its addressee, who is the card's engineer, or to an admin. A milestone's signature is its named signer's, the project's engineer's or an admin's.
- **A credential's ceiling narrows its principal.** A laptop's token holds its person's permissions less the personal and the configuring ones. An extension and an automation hold what their object declares. A turn is checked against its kind's table, on its own card.
- **One check.** Every endpoint and command runs `check(caller, permission, resource)` before it acts, and takes from it a permit, which only the check can make, in place of the caller. Its steps, in order: the caller's organisation is the resource's; the credential's ceiling allows the permission; where the permission is personal, the act is a person's own; and a grant of a role that holds it, or a relation that the table lists, gives it. It answers allow, with the grant or the relation that allowed, or deny, with the step, what is missing and who can grant it.
- **A closed board is closed on every face.** The feed, the stream, lists and search give a caller the boards that it may read, and a refusal about a board that it may not read is the one that an unknown card gets.
- **The install's role `owner` becomes the organisation's `admin`,** since an owner is now a card's, and the four built roles become four of the default roles. No policy is migrated: the policy's reader refuses the old word and names the new one.

## Alternatives

- **One context for identity and another for access.** Refused: the rule that a credential never exceeds its grants would be held on two sides of a boundary, and neither could keep it alone.
- **Fixed roles in the code.** Refused: an organisation cannot then give a person less than an engineer and more than a reporter.
- **The owner of a card as a role.** Refused: a role is given at a scope and holds on every card there; who a person is to one card is that card's data.
- **Grants that deny.** Refused: a role adds and nothing subtracts, so that what a person may do is read from what they were given.
- **Groups of members, and a mapping from a forge's teams.** Not built until a team asks: a team's own configuration code reads its forge's teams and writes members and grants.
- **A policy language,** or a separate engine of relationships. Refused for now: the check is typed code over data, and grants are already rows of subject, role and scope, so that either would be a second backend, or an export, on the day an organisation needs one.
- **Switches between observing a rule and enforcing it.** Refused: a rule that may be off is a rule that nobody knows is on.

## Consequences

- A golden file pins every default role, and every relation, against every permission, and a test holds that every endpoint and command names one.
- A command of the board takes a permit where it took an actor, so that none can run unchecked.
- The rename breaks the policy's files that say `owner`. It changes every sentence of access's page and of the board's page that says owner for the install's role: access's first token and its laws 4 and 5, and the board's law 3, its acceptance of a tag and its command table, among others.
- A person whom the policy does not list is no longer a guest, as access's law 7 says today: they hold no grant, so the check allows them nothing, and `guest` is a board's role, held only at a desk that admits guests.
- Not built yet, beyond actors, tokens, the four roles, the published list of permissions, the default roles, what each relation gives, and the check in its four steps, with a credential's ceiling and a grant's giving, as rules of access's domain that access's page states (laws 10 to 15): roles as data, grants kept and revoked, the permit that every endpoint and command takes, and the rename. The change that brings them writes the rules into access's page, [`docs/spec/access.md`](../spec/access.md), and the hub of [`crates/contexts/access/`](../../crates/contexts/access/AGENTS.md), and renames the role in the type, the pages and the policy's reader together. Each points here.
