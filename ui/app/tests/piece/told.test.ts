// SPDX-License-Identifier: Apache-2.0
// What the piece's adapter tells of what happened: which lines, by whom, and what it says of an agent.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import type { Entry } from "../../src/pages/piece/port.ts";
import { ask, CARD, comment, CREATED, line, PEOPLE } from "../helpers/card.ts";
import { read } from "../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Returns what the page is given of what happened to a card, by what it holds beside `CARD` and its lines. */
async function told(
  holds: Partial<CardView>,
  lines: readonly FeedItem[],
): Promise<readonly Entry[]> {
  const { port } = await read({ ...CARD, ...holds }, lines);
  return port.piece.activity;
}

/** A card that its reader took over. */
const TAKEN: Partial<CardView> = {
  holder: { who: "person", actor: PEOPLE.jun } as CardView["holder"],
};

/**
 * A tag that holds a piece is told among what happened to it, and no other tag is.
 *
 * Scenario: a card is made, then given the tag `billing`, then paused, then put aside, a line for each.
 *
 * Expected behavior:
 * - that it was paused, and that it was put aside, are each told with their instant and who did it;
 * - `billing` is not told, since no signed board draws such a line.
 */
test("a tag that holds a piece is told among what happened", async () => {
  const tags = [
    { tag: "billing", plain: true },
    { tag: "paused", plain: false },
    { tag: "quarantined", plain: false },
  ];
  const activity = await told({ tags }, [
    CREATED,
    line(2, PEOPLE.mira, "tag.added", { tag: "billing", plain: true }),
    line(3, PEOPLE.mira, "tag.added", { tag: "paused", plain: false }),
    line(4, PEOPLE.jun, "tag.added", { tag: "quarantined", plain: false }),
  ]);

  expect(activity).toEqual([
    { kind: "created", at: "2026-12-10T09:01:00Z", by: "Mira Okafor" },
    { kind: "paused", at: "2026-12-10T09:03:00Z", by: "Mira Okafor" },
    { kind: "quarantined", at: "2026-12-10T09:04:00Z", by: "Jun Hale" },
  ]);
});

/**
 * A long log is read to its end, a page at a time, and the page draws the last six of its lines that its
 * reader may read.
 *
 * Scenario: a card that waits to start has eight notes of its agent, and then one that is private, whose
 * words its reader may not read, which the feed answers in two pages.
 *
 * Expected behavior:
 * - the second page is asked for after the end of the first;
 * - the last six of the eight are drawn, and more stand earlier; the private one is not;
 * - nothing says that no agent has started it, since one wrote the notes.
 */
test("a long log is read a page at a time", async () => {
  const notes = Array.from({ length: 8 }, (_, at) =>
    line(at + 1, PEOPLE.agent, "note.added", { text: `Note ${String(at + 1)}` }),
  );
  const withheld: FeedItem = {
    seq: 9,
    card: "c-28",
    revision: 9,
    at: "2026-12-10T09:09:00Z",
    actor: PEOPLE.agent,
    via: "turn",
    kind: "note.added",
    to: "engineer",
  };
  const { port, asked } = await read(CARD, [...notes, withheld], { most: 5 });

  expect(asked.at(-1)?.to).toBe("GET /v1/orgs/quillmoor/feed?after=5&card=c-28");
  expect(port.piece.activity).toEqual([
    { kind: "note", at: "2026-12-10T09:03:00Z", says: "Note 3" },
    { kind: "note", at: "2026-12-10T09:04:00Z", says: "Note 4" },
    { kind: "note", at: "2026-12-10T09:05:00Z", says: "Note 5" },
    { kind: "note", at: "2026-12-10T09:06:00Z", says: "Note 6" },
    { kind: "note", at: "2026-12-10T09:07:00Z", says: "Note 7" },
    { kind: "note", at: "2026-12-10T09:08:00Z", says: "Note 8" },
  ]);
  expect(port.piece.earlier).toBe(true);
});

/** What is said last of a piece that no agent worked on, while it waits to start and once its reader took it over. */
const NOBODY = [[{ kind: "unstarted" }], []];

/** What is said last of one that an agent worked on. */
const AN_AGENT = [[], [{ kind: "saved", branch: "saved/PLT-28" }]];

/** Returns a line about a turn, which the engine writes as the platform. */
function engines(kind: string, payload: FeedItem["payload"] = {}): FeedItem {
  return { ...line(2, "a-platform", kind, payload), via: "engine" };
}

/** Lines that say that an agent worked on a piece, each alone, and three that say no such thing: a person's; that a turn started, which is written as the turn is offered; and that one ended because it was asked to stop, which it may have been before any agent ran. */
const LINES: readonly (readonly [string, FeedItem, typeof NOBODY | typeof AN_AGENT])[] = [
  ["a person's comment", line(2, PEOPLE.jun, "comment.added", { comment: "m-1" }), NOBODY],
  ["the start of a turn", engines("turn.started"), NOBODY],
  ["the end of a turn that was stopped", engines("turn.ended", { how: "stopped" }), NOBODY],
  ["the end of a turn that did its work", engines("turn.ended", { how: "completed" }), AN_AGENT],
  ["the start of an attempt", engines("attempt.started"), AN_AGENT],
  [
    "a note from a person's laptop",
    { ...line(2, PEOPLE.jun, "note.added", { text: "Reading" }), via: "laptop" },
    AN_AGENT,
  ],
  ["a turn's brief", line(2, PEOPLE.agent, "comment.added", { comment: "m-brief" }), AN_AGENT],
];

/**
 * That no agent has started a piece is said only where no line says that one did, and where an agent's
 * work is saved only where one worked.
 *
 * Scenario: a card that waits to start, and one that its reader took over, are read with one line beside
 * the one that made them: a person's comment, the start of a turn, the end of one that was stopped and
 * of one that did its work, the start of an attempt, a note, or a brief that a turn wrote.
 *
 * Expected behavior:
 * - after the person's comment, the start of a turn, which no agent may have taken yet, and the end of one
 *   that was stopped, which none may ever have taken, the first says that no agent has started it, and the
 *   second says nothing of saved work;
 * - after any other, the end of a turn that did its work among them, of which no report may have come, the
 *   first does not say so, and the second says where the agent's work is saved.
 */
test.for(LINES)("what is said of an agent after %s", async ([, one, said]) => {
  const given = [await told({}, [CREATED, one]), await told(TAKEN, [CREATED, one])];

  expect(
    given.map((entries) => entries.filter(({ kind }) => ["unstarted", "saved"].includes(kind))),
  ).toEqual(said);
});

/**
 * A note is told with whose agent wrote it, so that a person's laptop is not taken for the piece's own agent.
 *
 * Scenario: a card has two notes, one that came through a turn and one through Jun Hale's laptop.
 *
 * Expected behavior:
 * - the first is told as the piece's own agent's, and the second as that of an agent of Jun Hale's.
 */
test("a note from a laptop is told as that person's agent's", async () => {
  const activity = await told({}, [
    line(2, PEOPLE.agent, "note.added", { text: "Reading the schema" }),
    { ...line(3, PEOPLE.jun, "note.added", { text: "Reading the plan" }), via: "laptop" },
  ]);

  expect(activity).toEqual([
    { kind: "note", at: "2026-12-10T09:02:00Z", says: "Reading the schema" },
    { kind: "note", at: "2026-12-10T09:03:00Z", says: "Reading the plan", of: "Jun Hale" },
  ]);
});

/** A comment of Tomás Reyes's as it is told: as his, with when it reached the agent, or as an agent's. */
const WRITTEN = { kind: "comment", at: "2026-12-10T09:02:00Z", says: "Mind the lag." };
const HIS = {
  ...WRITTEN,
  by: { kind: "person", name: "Tomás Reyes" },
  reached: "2026-12-10T09:30:00Z",
};
const THE_AGENTS = { ...WRITTEN, by: { kind: "agent" } };

/** How the comment is told that came through each door. */
const DOORS: readonly (readonly [string, readonly object[]])[] = [
  ["page", [HIS]],
  ["cli", [HIS]],
  ["linear", [HIS]],
  ["slack", [HIS]],
  ["laptop", [{ ...WRITTEN, by: { kind: "agent", of: "Tomás Reyes" } }]],
  ["turn", [THE_AGENTS]],
  ["a door of a newer program's", [THE_AGENTS]],
  ["extension", []],
  ["engine", []],
];

/**
 * Words are told as a person's or as an agent's, by the door that they came through.
 *
 * Scenario: a comment that reached the agent is read, as it came through each door that the server
 * knows, and through one that it may add.
 *
 * Expected behavior:
 * - through the page, the command line and a connector it is told as the person's, with their name and
 *   when it reached the agent;
 * - through a turn, and a door that is not known, it is told as the agent's, and through a laptop as the
 *   agent's of the person whose laptop it is, and neither says that it reached the agent;
 * - an extension's and the platform's are left out, since no signed board says how one is told.
 */
test.for(DOORS)("words that came through %s are told as their writer's", async ([via, as]) => {
  const activity = await told(
    { comments: [...CARD.comments, comment("m-5", PEOPLE.tomas, "Mind the lag.")] },
    [{ ...line(2, PEOPLE.tomas, "comment.added", { comment: "m-5" }), via }],
  );

  expect(activity.filter(({ kind }) => kind === "comment")).toEqual(as);
});

/**
 * A question is told with who asked it, and whom, whether it is settled or open.
 *
 * Scenario: a paused card has three questions, none of which stands at the head of its page: its agent
 * asked its engineer one, which is answered; Tomás Reyes asked its reporter another, and its agent asked
 * everyone a third, and both are open. Its agent also asks for its brief to be accepted.
 *
 * Expected behavior:
 * - each question is told in its place, its own asker named, and whom it is for where that is one person;
 * - the ask to accept is not told, since no signed board draws such a line.
 */
test("a question that does not stand at the head is told, by who asked it", async () => {
  const activity = await told(
    {
      tags: [{ tag: "paused", plain: false }],
      asks: [
        ask("k-1", "question", "By day?", { settled: "answered" }),
        { ...ask("k-2", "question", "Which replica?", { to: "reporter" }), asker: PEOPLE.tomas },
        ask("k-3", "question", "When?", { to: "everyone" }),
        ask("k-4", "acceptance", "It is small."),
      ],
    },
    [
      line(1, PEOPLE.agent, "ask.put", { ask: "k-1" }),
      line(2, PEOPLE.tomas, "ask.put", { ask: "k-2" }),
      line(3, PEOPLE.agent, "ask.put", { ask: "k-3" }),
      line(4, PEOPLE.agent, "ask.put", { ask: "k-4" }),
      line(5, PEOPLE.jun, "tag.added", { tag: "paused", plain: false }),
    ],
  );

  const agent = { kind: "agent" };
  expect(activity).toEqual([
    { kind: "asked", at: "2026-12-10T09:01:00Z", by: agent, to: "Jun Hale", says: "By day?" },
    {
      kind: "asked",
      at: "2026-12-10T09:02:00Z",
      by: { kind: "person", name: "Tomás Reyes" },
      to: "Mira Okafor",
      says: "Which replica?",
    },
    { kind: "asked", at: "2026-12-10T09:03:00Z", by: agent, to: undefined, says: "When?" },
    { kind: "paused", at: "2026-12-10T09:05:00Z", by: "Jun Hale" },
  ]);
});

/**
 * Of two open questions, the one that stands at the head is told there alone, and the other below.
 *
 * Scenario: a card that waits on a person has two open questions for its reader: the first blocks
 * nothing, and the second is the one that the piece rests on.
 *
 * Expected behavior:
 * - the second stands at the head, and is not told among what happened;
 * - the first is told among what happened.
 */
test("a second open question is told below the first", async () => {
  const { port } = await read(
    {
      ...CARD,
      role: "needs_person",
      asks: [
        ask("k-1", "question", "Which name?", { blocking: false }),
        ask("k-2", "question", "When?"),
      ],
    },
    [
      line(1, PEOPLE.agent, "ask.put", { ask: "k-1" }),
      line(2, PEOPLE.agent, "ask.put", { ask: "k-2" }),
    ],
  );

  expect(port.piece.standing).toMatchObject({ kind: "question", question: "When?" });
  expect(port.piece.activity).toEqual([
    {
      kind: "asked",
      at: "2026-12-10T09:01:00Z",
      by: { kind: "agent" },
      to: "Jun Hale",
      says: "Which name?",
    },
  ]);
});
