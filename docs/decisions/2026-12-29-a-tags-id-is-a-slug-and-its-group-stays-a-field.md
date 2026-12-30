# A tag's id is a slug, as an object's is, and its group stays a field of the tag

Status: accepted

## Context

- **A tag is one of the things that an organisation configures, and each of those is an object,** whose id is a slug that its maker chooses and that never changes: [`2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md`](2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md). To be read and written as an object, a tag needs an id.
- **A tag had a name, which was any text but the empty one,** in the policy's file `tags.toml` and on a card alike. The form of an object's id is narrower: a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most ([`crates/wire/src/object/shape.rs`](../../crates/wire/src/object/shape.rs)).
- **A name such as `channel:night` is no slug.** Its first word repeats the tag's group, which the tag says in its field `group`. No rule reads a group out of a name: two tags are of one group where their `group` is one ([`crates/contexts/board/domain/src/tags.rs`](../../crates/contexts/board/domain/src/tags.rs)).

## Decision

On 29 December 2026 the maintainer decided it.

- **A tag's id is a slug,** in the form of an object's id, and is unique in the organisation.
- **A name that is no slug is refused:** in `tags.toml` as the policy is read, and in a command that names a tag.
- **A tag that the policy does not declare has an id of the same form,** since the policy may declare it later, and it is then the same tag.
- **A tag's group stays its field `group`.** No rule reads a group out of an id. A team that wants the group in the id writes it there by a convention of its own: `channel-night`, `shift-night`.
- **This reverses the rule that a tag's name may be any text but the empty one.** No earlier record states that rule, so none changes its status.
- **How a screen draws a tag and its group is not decided here.**

The rule's home is the board's page, [`docs/spec/board.md`](../spec/board.md).

## Alternatives

- **The name as `tags.toml` writes it is the id, a colon among its characters.** For it: a team keeps its own names as they are, nothing is renamed, and `channel:night` shows its group to whoever reads it. Refused:
  - One tag would be written in three ways: `"channel:night"` in quotes in `tags.toml`, `channel:night` on a command line, and `channel%3Anight` in an address, as the Rust and the TypeScript clients write a colon there. A slug is the same text in all three.
  - A tag would be the one object of the API whose id has a form of its own. A rule with one exception is two rules, for whoever writes a client and for whoever writes a policy.
  - An object is to be able to become a cluster's custom resource with nothing lost, and the form of an object's id is one that a cluster takes as a name.
  - A colon already divides two words in `tags.toml`: `kind:build` and `actor:night` say who may set a tag, and the program reads both halves. In an id it would look like the same division, and no rule would read it.

## Consequences

- **Whoever writes a policy** writes `[tag.channel-night]`, with no quotes, and `group = "channel"` where the tag is one of a group. A tag whose name is no slug is renamed, and what its old name told is said in its `means`. `paused` and `quarantined`, which every policy declares, are slugs already.
- **An id shows its group only where a team writes it so.** A hyphen does not show where the group ends, and nothing holds the id and the `group` alike. Two groups that each want a tag `night` need two ids.
- **The published shapes that hold a tag take fewer texts.** No release holds the wider ones. Each contract is named by a `Shape-Change` trailer, as [`2026-12-24-a-published-shape-loses-something-only-where-a-trailer-names-its-file-and-why.md`](2026-12-24-a-published-shape-loses-something-only-where-a-trailer-names-its-file-and-why.md) asks.
- **Nothing is migrated,** since no release has been cut. A store that an earlier build of the main branch kept, and that holds a tag of another form, does not read any more, and is made anew.
- Held by `each_id_that_is_a_slug_is_read_refused_and_published_alike`, in [`slugs.rs`](../../crates/wire/tests/wire/ids/slugs.rs), and `a_tag_whose_id_is_no_slug_is_refused_where_it_stands`, in [`reading.rs`](../../crates/wire/tests/wire/policy_check/reading.rs).
