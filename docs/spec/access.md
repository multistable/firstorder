# access

Who is asking, and what they may do. access is a generic context, and the lowest of [the four](contexts.md#3-the-order): every context asks it, and it uses none.

## Language

Owns:

- **actor**: who did an act: a person, an agent or the platform, which is the program acting for itself.
- **identity**: an actor's name in an outside place, by which a connector knows the person who wrote there.
- **token**: what a caller shows in order to act as an actor, until it ends: a person's own, a turn's for one card and one attempt, an extension's or a connector's.
- **kind (of session)**: what a session may read and do, as the policy states it: building is one kind, and investigating another.
- **scope**: what a piece of work may reach: the repositories to clone, and the paths that it may change.
- **read class**: how restricted a piece of data is, which decides who may read it.
- **role (of a person)**: what a person may do: an owner's, an engineer's, a reporter's or a guest's part.
- **reporter (a role)**: the role whose holder may only create cards, comment, and answer what is asked of them. Board owns **reporter (of a card)**, the person who asked for one, whatever their role.
- **sign-in**: a person signed in to the web pages.
- **caller**: who sends a command, as access knows them, one sort at a time: a person with their role (of a person), on a surface; a person's laptop, which acts as them; a turn of a kind of session, for one card, and whether its attempt is still live; an extension; a connector, acting for a person whom it identified; or the platform. The door that the act comes through, its via, follows from the caller.
- **surface**: where a person sends a command from, of the program's own two: the page or the command line.

Reads from below: nothing. access is the lowest context.

Translates at: where an outside identity is read: the one that a sign-in gives, or the one that a connector found, becomes an actor.

Never says: session, for a person signed in, which is a sign-in; lane; ledger.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both. This page states none.
