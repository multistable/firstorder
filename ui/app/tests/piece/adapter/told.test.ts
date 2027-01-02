// SPDX-License-Identifier: Apache-2.0
// What the piece's adapter tells of what happened: which lines, by whom, and what it leaves out.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import type { Entry } from "../../../src/pages/piece/port.ts";
import {
  ask,
  type Beside,
  CALLER,
  CARD,
  comment,
  CREATED,
  IN_LINE,
  line,
  PEOPLE,
  type Why,
} from "../../helpers/card.ts";
import { wordsOf } from "../../helpers/markup.ts";
import { framed } from "../../helpers/piece.tsx";
import { read } from "../../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** That an agent works on a card, in the server's words: nothing stands after its last line then. */
const AT_WORK: Why = { code: "at_work", says: "An agent is at work on the card." };

/** Returns what the page is given of what happened to a card, by what it holds beside `CARD`, its lines, and what the server says beside them, which is that an agent works on it where nothing is given. */
async function told(
  holds: Partial<CardView>,
  lines: readonly FeedItem[],
  beside: Beside = {},
): Promise<readonly Entry[]> {
  const { port } = await read({ ...CARD, ...holds }, lines, { why: AT_WORK, ...beside });
  return port.piece.activity;
}

/** Returns that somebody paused the card, or let it go, at as many minutes after 09:00 as given. */
function tagged(minute: number, actor: string, kind = "tag.added", tag = "paused"): FeedItem {
  return line(minute, actor, kind, { tag, plain: false });
}

/**
 * That somebody paused a piece, or took it over, is told while it stands so, and no longer.
 *
 * Scenario: Tomás paused a card, and let it go; Mira paused it, and Jun after her, as it stands. Somebody put the
 * tag `quarantined` on it, which the program took off. Jun took it over, and handed it back; Mira took it over, and
 * holds it.
 *
 * Expected behavior:
 * - the two pauses by which it stands paused are told, each with its instant and who did it, and the first is not;
 * - Mira's taking over is told, and Jun's is not;
 * - no other tag is told, since no signed board draws such a line.
 */
test("a pause and a taking over are told while the piece stands so", async () => {
  const by = { via: "page", at: "2026-12-10T09:04:00Z" };
  const paused = {
    ...by,
    by: PEOPLE.mira,
    also: [{ ...by, by: PEOPLE.jun, at: "2026-12-10T09:05:00Z" }],
  };
  const holder = { who: "person", actor: PEOPLE.mira } as CardView["holder"];
  const activity = await told({ paused, holder }, [
    CREATED,
    tagged(2, PEOPLE.tomas),
    tagged(3, PEOPLE.tomas, "tag.removed"),
    tagged(4, PEOPLE.mira),
    tagged(5, PEOPLE.jun),
    tagged(6, PEOPLE.tomas, "tag.added", "quarantined"),
    line(7, PEOPLE.jun, "card.taken"),
    line(8, PEOPLE.jun, "card.handed_back"),
    line(9, PEOPLE.mira, "card.taken"),
  ]);

  expect(activity).toEqual([
    { kind: "created", at: "2026-12-10T09:01:00Z", by: "Mira Okafor" },
    { kind: "paused", at: "2026-12-10T09:04:00Z", by: "Mira Okafor" },
    { kind: "paused", at: "2026-12-10T09:05:00Z", by: "Jun Hale" },
    { kind: "taken-over", at: "2026-12-10T09:09:00Z", by: "Mira Okafor" },
  ]);
});

/**
 * A long log is read to its end, a page at a time, and the page is given each of its lines that its reader may
 * read.
 *
 * Scenario: a card that waits to start has eight notes of its agent, and then one that is private, whose
 * words its reader may not read, which the feed answers in two pages.
 *
 * Expected behavior:
 * - the second page is asked for after the end of the first;
 * - the page has the eight, and nothing that stands earlier; the private one is not among them.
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
  const { port, asked } = await read(CARD, [...notes, withheld], { most: 5, why: AT_WORK });

  expect(asked.at(-1)?.to).toBe("GET /v1/orgs/quillmoor/feed?after=5&card=c-28");
  expect(port.piece.activity).toEqual([
    { kind: "note", at: "2026-12-10T09:01:00Z", says: "Note 1" },
    { kind: "note", at: "2026-12-10T09:02:00Z", says: "Note 2" },
    { kind: "note", at: "2026-12-10T09:03:00Z", says: "Note 3" },
    { kind: "note", at: "2026-12-10T09:04:00Z", says: "Note 4" },
    { kind: "note", at: "2026-12-10T09:05:00Z", says: "Note 5" },
    { kind: "note", at: "2026-12-10T09:06:00Z", says: "Note 6" },
    { kind: "note", at: "2026-12-10T09:07:00Z", says: "Note 7" },
    { kind: "note", at: "2026-12-10T09:08:00Z", says: "Note 8" },
  ]);
  expect(port.piece.earlier).toBe(false);
});

/**
 * Of a piece that is in line, what stands last is why its work does not begin, in the server's words.
 *
 * Scenario: a card that is in line is read, and the same card once an agent is at work on it.
 *
 * Expected behavior:
 * - after its one line the first has the server's sentence, as it came, and the second has nothing.
 */
test("a piece in line says why after what happened", async () => {
  const given = [await told({}, [CREATED], { why: IN_LINE }), await told({}, [CREATED])];

  const made = { kind: "created", at: "2026-12-10T09:01:00Z", by: "Mira Okafor" };
  expect(given).toEqual([[made, { kind: "unstarted", says: IN_LINE.says }], [made]]);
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

/** A comment of Tomás Reyes's as it is told: as his, or as an agent's. */
const WRITTEN = { kind: "comment", at: "2026-12-10T09:02:00Z", says: "Mind the lag." };
const HIS = { ...WRITTEN, by: { kind: "person", name: "Tomás Reyes" } };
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
  ["automation", []],
  ["engine", []],
];

/**
 * Words are told as a person's or as an agent's, by the door that they came through.
 *
 * Scenario: a comment is read, as it came through each door that the server knows, and through one that it may
 * add.
 *
 * Expected behavior:
 * - through the page, the command line and a connector it is told as the person's, with their name;
 * - through a turn, and a door that is not known, it is told as the agent's, and through a laptop as the
 *   agent's of the person whose laptop it is;
 * - an extension's, an automation's and the platform's are left out, since no signed board says how one is told;
 * - none says whether it reached the agent, which the server does not tell.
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
 * Scenario: a card has three questions, none of which waits for its reader, who has no part in it: its agent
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
    ],
    { caller: { ...CALLER, actor: PEOPLE.namesake } },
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
    { why: AT_WORK },
  );

  expect(port.piece.asks).toMatchObject({ kind: "question", question: "When?" });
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

/**
 * Whoever has no name is said by their part in the piece, and nobody by an id.
 *
 * Scenario: the policy names neither who asked for a card nor its engineer, nor Tomás, who has no part in it. Each
 * wrote a comment, and so did Mira's namesake, whom the feed alone names; and the page is read by another.
 *
 * Expected behavior:
 * - the first two are said by their parts, and Tomás as somebody; the fourth by the name that the feed gives;
 * - the page has no id, and no owner and no engineer, whom it has no name for.
 */
test("who has no name is said by their part, and never by an id", async () => {
  const wrote = [PEOPLE.mira, PEOPLE.jun, PEOPLE.tomas, PEOPLE.namesake];
  const { port } = await read(
    {
      ...CARD,
      people: [
        { actor: PEOPLE.jun, parts: ["engineer"] },
        { actor: PEOPLE.mira, parts: ["reporter", "owner"] },
        { actor: PEOPLE.tomas, parts: [] },
      ],
      comments: wrote.map((actor, at) => comment(`m-${String(at)}`, actor, "Mind the lag.")),
    },
    [
      CREATED,
      ...wrote.map((by, at) => line(at + 2, by, "comment.added", { comment: `m-${String(at)}` })),
    ],
    {
      why: AT_WORK,
      caller: { ...CALLER, actor: "a-noor", name: "Noor Ali" },
      named: [{ actor: PEOPLE.namesake, name: "June Hale" }],
    },
  );

  expect(port.piece.activity).toMatchObject([
    { kind: "created", by: "The reporter" },
    { by: { kind: "part", name: "The reporter" } },
    { by: { kind: "part", name: "The engineer" } },
    { by: { kind: "part", name: "Somebody" } },
    { by: { kind: "person", name: "June Hale" } },
  ]);
  expect([port.piece.owner, port.piece.engineer]).toEqual([undefined, undefined]);
  expect(JSON.stringify(port)).not.toMatch(/a-(?:mira|jun|tomas|noor)/u);
});

/** Words that no page draws as anybody's: each is private, or held for the engineer. */
const HIDDEN = "The margin is nine percent.";

/**
 * Words that are private or held back are never told among what happened, not to whoever may read them either, and
 * no mark says so but the server's own sentence.
 *
 * Scenario: a card has a private comment, a private note, a private question and its private answer, and an agent's
 * comment that is held for the engineer. It is read by somebody who may not read the private words, as the server
 * answers them; and by the engineer, to whom it gives every word, and for whom nothing waits but a question of
 * another kind.
 *
 * Expected behavior:
 * - both pages have the server's sentence, which says that an ask is open;
 * - neither has the words anywhere, nor an entry for any of them, nor an ask.
 */
test("private and held words are never told among what happened, and leave no mark", async () => {
  const why = { code: "asked", says: "An ask on the card is open. It waits for an answer." };
  const to = "reporter";
  const mine = { ...comment("m-1", PEOPLE.mira, HIDDEN), to, private: true };
  const held_for = { to: "everyone", private: false };
  const held = { ...comment("m-2", PEOPLE.agent, HIDDEN), to: "engineer", private: true, held_for };
  const question = { ...ask("k-1", "question", HIDDEN, { to, private: true }), private: true };
  const { body: _body, ...silent } = mine;
  const { put: _put, ...wordless } = question;
  const [noted, left] = [
    { text: HIDDEN, private: true },
    { ask: "k-1", words: HIDDEN },
  ];
  const lines = [
    line(2, PEOPLE.mira, "comment.added", { comment: "m-1" }),
    line(3, PEOPLE.agent, "comment.added", { comment: "m-2" }),
    line(4, PEOPLE.agent, "note.added", noted),
    line(5, PEOPLE.agent, "ask.put", { ask: "k-1" }),
    line(6, PEOPLE.mira, "ask.answered", left),
  ];
  const bare = lines.map(({ payload: _payload, ...one }) => ({ ...one, to }));
  const guest = { caller: { ...CALLER, actor: PEOPLE.tomas, name: "Tomás Reyes" }, why };
  const pages = [
    await read({ ...CARD, comments: [silent], asks: [wordless] }, bare, guest),
    await read({ ...CARD, comments: [mine, held], asks: [question] }, lines, { why }),
  ];

  for (const { port } of pages) {
    expect(port.piece).toMatchObject({ standing: { kind: "said", says: why.says }, activity: [] });
    expect(port.piece.asks).toBeUndefined();
    expect(wordsOf(framed(port, "desk"))).toContain(why.says);
    expect(JSON.stringify(port)).not.toContain(HIDDEN);
  }
});

/**
 * A private question stands before whom it asks, with no word that it is private.
 *
 * Scenario: a card has an open question, private and put to its reporter, and a private comment of the reporter's
 * own. The reporter reads it.
 *
 * Expected behavior:
 * - the question is what the piece asks of them, and its words stand on the page once;
 * - nothing says that it is private, and neither it nor the comment is told among what happened.
 */
test("a private question stands before whom it asks, with no word that it is private", async () => {
  const to = "reporter";
  const question = { ...ask("k-1", "question", HIDDEN, { to, private: true }), private: true };
  const own = { ...comment("m-1", PEOPLE.mira, "Ask me first."), to, private: true };
  const { port } = await read(
    { ...CARD, comments: [own], asks: [question] },
    [
      line(2, PEOPLE.agent, "ask.put", { ask: "k-1" }),
      line(3, PEOPLE.mira, "comment.added", { comment: "m-1" }),
    ],
    { caller: { ...CALLER, actor: PEOPLE.mira, name: "Mira Okafor" } },
  );
  const words = wordsOf(framed(port, "desk"));

  expect(port.piece.asks).toMatchObject({ kind: "question", question: HIDDEN });
  expect(port.piece.activity.filter(({ kind }) => kind !== "unstarted")).toEqual([]);
  expect(words.split(HIDDEN)).toHaveLength(2);
  expect(words).not.toMatch(/private|Ask me first/iu);
});
