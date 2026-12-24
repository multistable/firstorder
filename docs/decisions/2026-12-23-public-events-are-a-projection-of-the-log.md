# Public events are a projection of the log, sent to webhooks on the Standard Webhooks wire, with the log as the outbox

Status: accepted

## Context

- **What the log is.** The record of what happened, in the order it happened. Each line has its `seq` in the whole log, the card and the card's revision where it is about one, and an event of a kind that may grow: [`docs/spec/board.md`](../spec/board.md), and the word **entry** of [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md). The schema of a line is published, in [`contracts/events.json`](../../contracts/events.json).
- **Who reads it today.** The **feed** is the log as a reader outside follows it, from the place that the reader names, and a **follower** keeps its own place in it: the board's page. Its one follower today is flow's engine, inside the program ([`crates/contexts/flow/application/src/follow.rs`](../../crates/contexts/flow/application/src/follow.rs)), and no endpoint serves it yet. A line carries the whole of its event, a card's own words included: [`contracts/events.json`](../../contracts/events.json).
- **Two words are the board's already.** An **event** is what happened on a card, and an **endpoint** is a method and a path of the program's own API: the board's page. This widens board's *event*, which today is what happened on a card: a public event may also be what happened on a board or in the organisation, and board's page says so with the catalogue's first code.
- **A team that builds on the program needs to be told what happened,** without following the whole feed and without being given words that it may not read: a deployment pipeline, a chat bot, a report.
- **A message sent over the network can be lost, repeated or late,** and a receiver that is down for a day must not lose a day of events.

## Decision

- **Three parts make the layer.** The **catalogue** lists which kinds of the log's events are public, each with a thin payload, a schema and an example, in one file of `contracts/`, as OpenAPI 3.1's `webhooks`. The **stream**, `GET /v1/orgs/{org}/events?after=<seq>`, gives the same events in the log's order, a page at a time or held open. A **webhook** is an address that a team registers, with the kinds of event that it wants, for one board or for every board, and the server sends each matching event there.
- **A public event is an event of the log that the catalogue lists,** projected to a thin payload. Its type is the event's own kind, and one line of the log gives one public event at most. The log grows freely, and the catalogue only grows: a kind or a field is never taken away, and a kind whose meaning must change becomes a new kind of the log.
- **A payload is thin:** ids, what changed, and the address to read the rest from. It never carries a card's private words, a transcript or a secret, so that a webhook needs no classification.
- **An event's id is its organisation and its `seq`,** the same in the stream, in every retry and in every replay, so that a consumer drops what it has seen. An event is sent at least once.
- **No order is promised across events.** Each carries its `seq` and, where it is about a card, the card's revision, so that a consumer can discard what is stale. A consumer that needs the order reads the stream.
- **The wire is Standard Webhooks:** the headers `webhook-id`, `webhook-timestamp` and `webhook-signature`; HMAC-SHA256 over the id, the time and the body; a body of `type`, `timestamp` and `data`. A consumer checks it with any library of that standard, and each of the program's clients carries the helper, which refuses a time more than five minutes from its own clock.
- **The log is the outbox.** A dispatcher follows each organisation's log from its own place, as a follower does, and writes one **send** for each event and each webhook that wanted it at that point of the log, unique by event and webhook, in one unit with its place. A webhook's own changes are lines of the same log, so the dispatcher knows what each webhook was when an event happened: a new webhook is sent nothing from before it existed. Nothing is written twice, and nothing is lost between a commit and a send.
- **Retries follow one schedule, with jitter, over about three days:** at once, then after 5 seconds, 5 and 30 minutes, and 2, 5, 10, 14, 20 and 24 hours. Only a 2xx is success, and a redirect is a failure. `410` disables the webhook, and `retry-after` is honoured. A **try** times out at 15 seconds, and one webhook has four sends in flight at most. Each try is kept 30 days.
- **A webhook that only fails for five days is disabled,** and whoever made it and the organisation's admins are told once. Its disabling is itself a line of the log, and a public event. While it is disabled nothing is sent to it, and only a replay fills the gap.
- **Replay** sends a webhook the events after a `seq`, or within a span of time, under their own ids, and skips any that is already sent or waiting. It first says how many it would send. It sends what the catalogue lists now, so a consumer may be sent a past fact whose kind was not yet public when it happened.
- **A webhook's secret is made by the server,** shown once and kept sealed. A new webhook is `pending`, and is sent nothing, until its secret has been shown, so that nothing is signed with a secret that nobody holds. A rotation keeps the old secret valid for a day, with both signatures sent.
- **Sending is guarded.** HTTPS alone, on port 443 unless the deployment allows another. The address is resolved, checked and connected to as checked, and no redirect is followed. Private, loopback, link-local, metadata, carrier-grade, multicast, broadcast and unspecified ranges are refused, in IPv4 and in IPv6, and an IPv6 address that carries an IPv4 one is read as that one. A self-hosted deployment may allow subnets of its own.
- **Local work needs no tunnel:** a command reads the stream and posts each event to a local address, signed as the server would sign it.
- **Who may make one.** A board's maintainer makes a webhook for that board, and only an admin makes one for every board, so that no webhook is sent a board's events that its maker could not read.
- **The feed stays the whole log,** which extensions and desks are to follow closely, and the stream is its public projection. Inwards, an outside system's events become demand through a `program` channel.

## Alternatives

- **A table of outgoing messages written beside each change.** Refused: the log already holds every event once, in order, in the same unit as the change, and a second record of it could disagree.
- **A whole line in each payload.** Refused: every webhook would then need a classification of what it may be sent, and a leaked address would leak a card's words.
- **Order promised across events.** Refused: one slow or failed send would hold every later one. The stream gives the order to whoever needs it.
- **A signature scheme of the program's own.** Refused: every consumer would write a verifier, where a public standard has libraries already.
- **A delivery service run by someone else.** Refused: a self-hosted deployment would need it too, and the log already holds what a dispatcher needs.
- **Retrying for an hour, or for ever.** Refused: an hour loses a receiver's day of downtime, and for ever keeps a dead address busy. About three days covers a long weekend, and replay covers the rest.

## Consequences

- An event's id never changes, so a kind that is made public later can be replayed from the start of the log.
- A consumer must drop what it has seen and discard what is stale; the event's id and the card's revision are what it needs to do so.
- What a webhook did is read by command and on a screen: each send, each try and why it failed.
- Not built yet: the catalogue, the stream, webhooks, sends, the dispatcher, replay and the guard. The change that brings them writes *public event*, *webhook*, *send* and *try* into the board's page, [`docs/spec/board.md`](../spec/board.md); the catalogue into `contracts/`, generated from the types; and the wire and the guard into the hub of the crate of [`crates/mechanisms/`](../../crates/mechanisms/AGENTS.md) that holds them. Each points here.
