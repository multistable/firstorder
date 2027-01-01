// SPDX-License-Identifier: Apache-2.0
// What a piece asks of its reader: which of its open asks the page is given, and of a piece that is read at the
// address of one of them, that it is that one, that nothing but a reading is asked of the server, and to which
// ask an answer then goes.
import type { AskView, CardView, KnownPart } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import type { PiecePort } from "../../src/pages/piece/port.ts";
import { ask, CARD, CREATED, line, PEOPLE } from "../helpers/card.ts";
import { read } from "../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The asks of a card, each with the line that put it. */
const ASKS: readonly AskView[] = [
  ask("k-1", "question", "Which name?", { blocking: false }),
  ask("k-2", "question", "When?"),
  ask("k-3", "question", "By day?", { settled: "answered" }),
  ask("k-4", "question", "Whose is it?", { to: "reporter" }),
  ask("k-5", "acceptance", "It is small."),
];
const PUT: readonly FeedItem[] = [
  CREATED,
  ...ASKS.map((one, at) => line(at + 2, PEOPLE.agent, "ask.put", { ask: one.ask })),
];

/** A card that rests on the second of them, and is read by its engineer. */
const RESTS: CardView = { ...CARD, role: "needs_person", asks: [...ASKS] };

/** What a page has of a question that waits for its reader, and of one that does not: the ask before them, and what it tells among what happened. */
const THEIRS = ["k-2", []] as const;
const ANOTHERS = [undefined, ["When?"]] as const;

/** Who an ask is for, a reader's parts in the piece, and what their page has of it. */
const FOR: readonly (readonly [string, readonly KnownPart[], typeof THEIRS | typeof ANOTHERS])[] = [
  ["everyone", ["owner"], THEIRS],
  ["everyone", ["reporter", "creator"], THEIRS],
  ["everyone", ["holder"], THEIRS],
  ["everyone", ["engineer"], THEIRS],
  ["everyone", ["creator"], ANOTHERS],
  ["everyone", [], ANOTHERS],
  ["reporter", ["reporter"], THEIRS],
  ["reporter", ["owner", "engineer"], ANOTHERS],
  ["engineer", ["engineer"], THEIRS],
  ["engineer", ["reporter", "owner", "holder"], ANOTHERS],
  ["duplicate_reporters", ["reporter"], ANOTHERS],
];

/**
 * An ask is said to wait for its reader only where it does, by their part in the piece.
 *
 * Scenario: a card has one open question, for everyone, for its reporter, for its engineer and for the reporters of
 * its duplicates, and is read by somebody who has the parts given, or none.
 *
 * Expected behavior:
 * - whoever the question is for has it before them, and one to everyone is for whoever owns, reported, holds or
 *   builds the card, and not for whoever only made it or reads it;
 * - to every other it is told among what happened, as anything that somebody asked.
 */
test.for(FOR)("an ask for %s, to a reader who is its %s", async ([to, parts, has]) => {
  const { port } = await read(
    {
      ...CARD,
      people: [{ actor: PEOPLE.jun, name: "Jun Hale", parts: [...parts] }],
      asks: [ask("k-2", "question", "When?", { to })],
    },
    [line(2, PEOPLE.agent, "ask.put", { ask: "k-2" })],
  );

  expect([port.piece.asks?.ask, told(port)]).toEqual(has);
});

/** Open asks of a card's engineer, in the order in which they were put, and the one that the page draws. */
const DRAWN: readonly (readonly [string, readonly AskView[], string | undefined])[] = [
  [
    "one that holds its work up, put after one that does not",
    [
      ask("k-1", "question", "Which name?", { blocking: false }),
      ask("k-2", "question", "When?"),
      ask("k-3", "question", "By day?"),
    ],
    "k-2",
  ],
  [
    "the older of two that hold nothing up",
    [
      ask("k-1", "question", "Which name?", { blocking: false }),
      ask("k-2", "question", "When?", { blocking: false }),
    ],
    "k-1",
  ],
  ["the yes to its brief", [ask("k-5", "acceptance", "It is small.")], "k-5"],
  [
    "none, of a sign-off and of agent's words that are held, which no board of a piece draws",
    [ask("k-1", "signoff", "Its checks passed."), ask("k-2", "held", "It is done.")],
    undefined,
  ],
];

/**
 * Of several asks that wait for the reader, the page draws the one that holds the piece's work up.
 *
 * Scenario: a card has three open questions, the first of which blocks nothing; two that block nothing; an open
 * ask for the yes to its brief, in no role that waits for one; and a sign-off and held words alone.
 *
 * Expected behavior:
 * - the page is given the first of those that block, or else the first of all, and the yes to the brief as any;
 * - what no board of a piece draws is not given, and no other word takes its place.
 */
test.for(DRAWN)("a piece asks %s", async ([, asks, drawn]) => {
  const lines = asks.map((one, at) => line(at + 2, PEOPLE.agent, "ask.put", { ask: one.ask }));
  const { port } = await read({ ...CARD, asks: [...asks] }, lines);

  expect(port.piece.asks?.ask).toBe(drawn);
});

/** Returns the questions that the page tells among what happened. */
function told({ piece }: PiecePort): string[] {
  return piece.activity.flatMap((entry) => (entry.kind === "asked" ? [entry.says] : []));
}

/**
 * Opened at an ask's address, the page asks that one, and nothing is sent, taken or begun.
 *
 * Scenario: a card has four questions: the first blocks nothing, the second is the one that it rests on, the
 * third is settled and the fourth is another person's. It is read at the address of the first, and as ever.
 *
 * Expected behavior:
 * - both make the same calls, which read alone and carry no key;
 * - the page asks the first, and still says where the piece stands; the second is told among what happened in
 *   the place of the first.
 */
test("the page opened at an ask's address asks it, and only reads", async () => {
  const ever = await read(RESTS, PUT);
  const { port, asked } = await read(RESTS, PUT, { ask: "k-1" });

  expect(asked).toEqual(ever.asked);
  expect(new Set(asked.map(({ to, key }) => [to.split(" ")[0], key].join(" ")))).toEqual(
    new Set(["GET "]),
  );
  expect(port.piece.opened).toMatchObject({ kind: "question", question: "Which name?" });
  expect(port.piece.standing).toEqual(ever.port.piece.standing);
  expect([told(ever.port), told(port)]).toEqual([
    ["Which name?", "By day?", "Whose is it?"],
    ["When?", "By day?", "Whose is it?"],
  ]);
});

/** What an address names that opens the page as ever, and the card that it is read on. */
const NAMES: readonly (readonly [string, string, CardView])[] = [
  ["an ask that is settled already", "k-3", RESTS],
  ["an ask that is another person's", "k-4", RESTS],
  ["what no ask of the piece is called", "k-9", RESTS],
  [
    "the yes to a brief that has one",
    "k-5",
    {
      ...RESTS,
      asks: [...ASKS.slice(0, 4), ask("k-5", "acceptance", "Yes?", { settled: "answered" })],
    },
  ],
  [
    "a question that offers no answer",
    "k-6",
    { ...RESTS, asks: [...ASKS, ask("k-6", "question", "Why?", { options: [] })] },
  ],
  [
    "an ask of a piece that closed since",
    "k-1",
    { ...RESTS, role: "done", closed: { at: "2026-12-10T09:08:00Z", how: "answer" } },
  ],
];

/**
 * An address that names no ask which waits for the reader opens the page as ever.
 *
 * Scenario: a card is read at the address of an ask that is settled, of another person's, of none that it
 * has, of the yes to its brief once that was given, of a question that words alone would answer, and of one that
 * was open when the piece closed; and each time as ever.
 *
 * Expected behavior:
 * - the page says of the piece what it says as ever, and was opened at no ask.
 */
test.for(NAMES)("the address of %s opens the page as ever", async ([, name, card]) => {
  const lines = [
    ...PUT,
    line(7, PEOPLE.jun, "card.accepted"),
    line(8, PEOPLE.agent, "card.closed", { how: "answer", words: "Two settled late." }),
  ];
  const ever = await read(card, lines);
  const { port } = await read(card, lines, { ask: name });

  expect(port.piece.opened).toBeUndefined();
  expect(port.piece).toEqual(ever.port.piece);
});

/**
 * The answer that is given on a page that was opened at an ask is that ask's, and the yes is the brief's.
 *
 * Scenario: a paused card, whose brief waits for a yes, is opened at the address of a question that it does
 * not rest on, and an option of it is taken; then it is opened at the address of that yes, which is given.
 *
 * Expected behavior:
 * - the piece is still said to be paused;
 * - the first sends the answer to the ask that the address names, and the second accepts the brief by its
 *   revision, each once.
 */
test("the answer goes to the ask that the page was opened at", async () => {
  const why = { code: "paused", says: "The card is paused." };
  const paused = { by: PEOPLE.mira, via: "page", at: "2026-12-10T09:07:00Z" };
  const card = { ...RESTS, paused };
  const first = await read(card, PUT, { why, ask: "k-1" });
  await first.port.acts.answer("night");
  const second = await read(card, PUT, { why, ask: "k-5" });
  await second.port.acts.accept();

  expect(first.port.piece.standing).toMatchObject({ kind: "paused" });
  expect(second.port.piece.opened).toMatchObject({ kind: "brief", why: "It is small." });
  const sent = [first, second].map(({ asked }) =>
    asked.filter(({ to }) => to.startsWith("POST")).map(({ to, body }) => [to, body]),
  );
  expect(sent).toEqual([
    [["POST /v1/orgs/quillmoor/cards/c-28/answer", { ask: "k-1", option: "night" }]],
    [["POST /v1/orgs/quillmoor/cards/c-28/accept", { brief_revision: 3 }]],
  ]);
});
