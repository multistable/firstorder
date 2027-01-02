// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the asks that wait for its reader, and the command that each act on one
// of them is.
import type { Waiting } from "firstorder/contracts/asks-page";
import { afterEach, expect, test, vi } from "vitest";

import { type Facts, overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Acts, Asked } from "../../src/pages/overview/port.ts";
import type { Read } from "../../src/shell/again.ts";
import { type Send, sender } from "../../src/shell/calls.ts";
import type { Asked as Request } from "../helpers/card.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { askedCard, listed, waiting, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** What a test gives a reading beside the asks: how many a page of their list holds, the card that has no brief, and the page's sender. */
interface Given {
  readonly most?: number;
  readonly unbriefed?: string;
  readonly send?: Send;
}

/** Reads a day on which one card is open and these asks wait, and returns what the reading gives and what was asked. */
async function read(
  asks: readonly Waiting[],
  { most = 100, unbriefed = "", send = sender() }: Given = {},
): Promise<{ reading: Read<Facts>; asked: Request[] }> {
  const cards = [listed(1, "platform", "working")];
  const asked = serve(working({ cards, asks, most, unbriefed }));
  const { calls } = overviewOf(CREDENTIALS, send, vi.fn<() => void>());
  await calls.who();
  const reading = await calls.whole();
  return { reading, asked };
}

/** The day was not read, where the test asks for its facts. */
class NotRead extends Error {}

/** Returns the facts of a reading. */
function factsOf(reading: Read<Facts>): Facts {
  if (reading.kind !== "read") {
    throw new NotRead(reading.kind);
  }
  return reading.facts;
}

/** Returns the asks that a reading gives the page. */
function asksOf(reading: Read<Facts>): readonly Asked[] {
  const { stands } = factsOf(reading);
  return stands.kind === "today" ? stands.asks : [];
}

/** The two answers of a question, as the list tells them. */
const OPTIONS = [
  { key: "night", text: "At night" },
  { key: "day", text: "By day" },
];

/** What waits for the reader, a kind at a time: what the server says of an ask, and what it wants. */
const WANTS = [
  [
    "a question with an answer recommended",
    waiting(1, "question", { options: OPTIONS, recommend: "day" }),
    {
      kind: "question",
      options: [
        { option: "night", says: "At night", recommended: false },
        { option: "day", says: "By day", recommended: true },
      ],
    },
  ],
  [
    "a question with none recommended",
    waiting(1, "question", { options: OPTIONS }),
    {
      kind: "question",
      options: [
        { option: "night", says: "At night", recommended: false },
        { option: "day", says: "By day", recommended: false },
      ],
    },
  ],
  ["an acceptance", waiting(1, "acceptance"), { kind: "acceptance" }],
  ["a sign-off", waiting(1, "signoff"), { kind: "sign-off" }],
] as const;

/**
 * An ask of each kind that a signed board draws is given with what it wants, and the thing that it is about.
 *
 * Scenario: one ask waits: a question with two answers, the second of them recommended, and one with none
 * recommended; a card's brief to accept; and a change to sign off.
 *
 * Expected behavior:
 * - the question has its answers in their order, with the one that is recommended said so;
 * - the acceptance and the sign-off are each said to be what they are;
 * - each has the piece's key and title, its card's id and its project's, when it was put and its words, and is
 *   named by the number of its line; and the address of the piece's page.
 */
test.for(WANTS)("an ask that is %s is given with what it wants", async ([, asked, wants]) => {
  const { reading } = await read([asked]);

  expect(asksOf(reading)).toEqual([
    {
      ask: "1",
      card: "c-1",
      project: "platform",
      thing: {
        kind: "piece",
        key: "QUI-1",
        title: "Move the billing store",
        href: "/pieces/QUI-1",
      },
      wants,
      asked: "2026-12-10T12:15:00Z",
      says: "Its checks passed.",
    },
  ]);
});

/**
 * The list of the asks is read to its end, in the server's order.
 *
 * Scenario: five asks wait, which the server lists two to a page.
 *
 * Expected behavior:
 * - three pages are asked for, each but the first by the `after` of the page before;
 * - the page is given the five, the one that was put first first.
 */
test("the asks are read over every page, the oldest first", async () => {
  const five = [3, 5, 8, 13, 21].map((line) => waiting(line, "signoff"));
  const { reading, asked } = await read(five, { most: 2 });

  expect(asked.map(({ to }) => to).filter((to) => to.includes("/asks"))).toEqual([
    "GET /v1/orgs/quillmoor/asks",
    "GET /v1/orgs/quillmoor/asks?after=5",
    "GET /v1/orgs/quillmoor/asks?after=13",
  ]);
  expect(asksOf(reading).map(({ ask }) => ask)).toEqual(["3", "5", "8", "13", "21"]);
});

/** An ask whose words the server leaves out, and its kind with them. */
function wordless(): Waiting {
  const { kind: _kind, question: _question, ...rest } = waiting(2, "question").ask ?? {};
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the fields that every ask has are those of `waiting`
  return { ask: { ...rest, private: true } as NonNullable<Waiting["ask"]> };
}

/** What may wait that the page has no press for, and what it is given of it. */
const PRESSLESS = [
  ["a question that offers no answer", waiting(2, "question"), { kind: "question", options: [] }],
  ["a trial", waiting(2, "trial", { options: OPTIONS }), { kind: "question", options: [] }],
  [
    "an ask of a kind that the page does not know",
    waiting(2, "budget", { options: OPTIONS }),
    { kind: "question", options: [] },
  ],
  ["whether to pass on an agent's words", waiting(2, "held"), { kind: "held" }],
] as const;

/**
 * An ask whose words can be read is never passed over, whatever it asks for.
 *
 * Scenario: a sign-off waits, and beside it one thing that the page has no press for: a question that words of
 * the reader's own would answer; a trial, which says what may be answered; an ask of a kind that a newer server
 * may know; and an agent's words that are held, which are passed on elsewhere.
 *
 * Expected behavior:
 * - the page is given both, the second with its words, and with nothing to choose from;
 * - it is not told that something waits whose words it does not have.
 */
test.for(PRESSLESS)("%s is given with its words, and no answer", async ([, asked, wants]) => {
  const { reading } = await read([waiting(1, "signoff"), asked]);

  expect(asksOf(reading)).toMatchObject([
    { ask: "1", wants: { kind: "sign-off" } },
    { ask: "2", says: "Its checks passed.", wants },
  ]);
  expect(factsOf(reading).stands).not.toHaveProperty("unsaid");
});

/** Returns the refusal of one card, as the server writes it, by its code. */
function unread(code: string, retryable = false): object {
  const error = { code, class: "conflict", message: "The card does not read.", retryable };
  return { ok: false, command: "show", error, fix: "Ask later.", next_actions: [] };
}

/** Reads a day on which three asks wait, the second of them for the yes to the brief of a card that is refused so. */
async function readBeside(refused: object): Promise<Read<Facts>> {
  const asks = [waiting(1, "acceptance"), waiting(2, "acceptance"), waiting(3, "signoff")];
  const answers = working({ asks });
  serve((asked) => (asked.to === "GET /v1/orgs/quillmoor/cards/c-2" ? refused : answers(asked)));
  const { calls } = overviewOf(CREDENTIALS, sender(), vi.fn<() => void>());
  await calls.who();
  return calls.whole();
}

/**
 * A card that the server does not read holds up its own ask alone.
 *
 * Scenario: three asks wait, the second of them for the yes to a brief. The server does not read that card, since a
 * newer one wrote on it, or by a fault of its own.
 *
 * Expected behavior:
 * - the day is read, and each of the three stands with its words, in its place;
 * - the second is said to be of a card that is not read, and an accept of it sends nothing; the first is as any.
 */
test.for(["newer_card", "bug"])(
  "an ask of a card that is refused with %s holds up no other",
  async (code) => {
    const reading = await readBeside(unread(code));
    expect(reading).toMatchObject({ kind: "read" });
    const ended = await factsOf(reading).acts.accept("2");

    expect(asksOf(reading).map(({ ask, says, wants }) => [ask, says, wants])).toEqual([
      ["1", "Its checks passed.", { kind: "acceptance" }],
      ["2", "Its checks passed.", { kind: "acceptance", unread: true }],
      ["3", "Its checks passed.", { kind: "sign-off" }],
    ]);
    expect(ended).toHaveProperty("message");
  },
);

/**
 * A refusal that is of no single card is that of the day, whichever call it answers.
 *
 * Scenario: three asks wait, and the read of one's card is refused since the sign-in is over, since the
 * organisation is the reader's no more, and since the server is busy.
 *
 * Expected behavior:
 * - no day is given, but that refusal.
 */
test.for([
  ["not_signed_in", false],
  ["no_organisation", false],
  ["busy", true],
] as const)("a card that is refused with %s gives no day", async ([code, retryable]) => {
  const reading = await readBeside(unread(code, retryable));

  expect(reading).toMatchObject({ kind: "refused", refused: { code } });
});

/** What may wait that the reader gets no words of. */
const UNSAID: readonly (readonly [string, Waiting])[] = [
  ["an ask whose words are left out", wordless()],
  [
    "an ask that the server cannot read",
    { unreadable: { line: 2, why: "newer", card: askedCard(2) } },
  ],
  ["something that is no ask", {}],
];

/**
 * What waits and has no words for the reader has no row, and the day says that there is more than it draws.
 *
 * Scenario: a sign-off waits, and beside it one thing that the server gives no words of: a private ask whose words
 * are left out; one whose line the server does not read; and something of a sort that is not known at all. Then
 * that thing waits alone.
 *
 * Expected behavior:
 * - the sign-off is given, and the other is not made up, but the page is told of it each time.
 */
test.for(UNSAID)("a day on which %s waits says that it is not all said", async ([, asked]) => {
  const [both, alone] = [await read([waiting(1, "signoff"), asked]), await read([asked])];

  expect(factsOf(both.reading).stands).toMatchObject({ asks: [{ ask: "1" }], unsaid: true });
  expect(factsOf(alone.reading).stands).toMatchObject({ asks: [], unsaid: true });
});

/**
 * A title and a question are passed as they were written, the text in them that a reader does not see too.
 *
 * Scenario: the title of a card and the question on it each hold a character of no width, and the server
 * says that they hide text.
 *
 * Expected behavior:
 * - the page is given both with not a character changed, as the page of a piece is given its title.
 */
test("a title and a question that hide text are passed as they were written", async () => {
  const card = { ...askedCard(1), title: "Move\u200B the store", title_hides: true };
  const { reading } = await read([
    waiting(1, "signoff", { card, question: "Sign\u200B it?", put_hides: true }),
  ]);

  expect(asksOf(reading)).toMatchObject([
    { thing: { title: "Move\u200B the store" }, says: "Sign\u200B it?" },
  ]);
});

/** Where the commands about a card are sent. */
const CARD = (number: number): string => `POST /v1/orgs/quillmoor/cards/c-${String(number)}`;

/** What a sign-off sets: the check that a landing reads. */
const SIGNED_OFF = { check: "signoff", subject: "card", state: "passed" };

/** Four asks, each on a card of its own. */
const FOUR = [
  waiting(1, "question", { options: OPTIONS }),
  waiting(2, "acceptance"),
  waiting(3, "signoff"),
  waiting(4, "signoff"),
];

/**
 * Each act on an ask is one command, to the card that the ask stands on.
 *
 * Scenario: four asks wait, each on another card. The reader answers the first, accepts the second, signs
 * off the third and takes over the piece of the fourth.
 *
 * Expected behavior:
 * - each of the four sends its own command to its own ask's card, under a key of its own, and is done;
 * - the acceptance names the revision of the card's brief, and not how many lines are about the card;
 * - the sign-off sets the check that a landing reads, and names the card's revision as it was first read;
 * - the page is given no other act, so that it has no press for one that no command is.
 */
test("each act is one command to the card of its ask", async () => {
  const { reading, asked } = await read(FOUR);
  const { acts } = factsOf(reading);
  asked.length = 0;
  const ended = await Promise.all([
    acts.answer("1", "night"),
    acts.accept("2"),
    acts.signOff("3"),
    acts.takeOver("4"),
  ]);

  expect(ended).toEqual(["done", "done", "done", "done"]);
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    [`${CARD(1)}/answer`, { ask: "k-1", option: "night" }],
    [`${CARD(2)}/accept`, { brief_revision: 3 }],
    [`${CARD(3)}/check?expect=43`, SIGNED_OFF],
    [`${CARD(4)}/take`, {}],
  ]);
  expect(new Set(asked.map(({ key }) => key)).size).toBe(4);
  expect(Object.keys(acts).toSorted()).toEqual(["accept", "answer", "signOff", "takeOver"]);
});

/** Each act on an ask by the ask's name, on an ask of a kind that a page may offer it at; and what it sends to the cards `c-1` and `c-9`, whose briefs stand at their second and their tenth revision. */
const ACTS: readonly (readonly [
  string,
  string,
  (acts: Acts, name: string) => Promise<unknown>,
  readonly (readonly [string, unknown])[],
])[] = [
  [
    "answer",
    "question",
    (acts, name) => acts.answer(name, "night"),
    [
      [`${CARD(1)}/answer`, { ask: "k-1", option: "night" }],
      [`${CARD(9)}/answer`, { ask: "k-1", option: "night" }],
    ],
  ],
  [
    "acceptance",
    "acceptance",
    (acts, name) => acts.accept(name),
    [
      [`${CARD(1)}/accept`, { brief_revision: 2 }],
      [`${CARD(9)}/accept`, { brief_revision: 10 }],
    ],
  ],
  [
    "sign-off",
    "signoff",
    (acts, name) => acts.signOff(name),
    [
      [`${CARD(1)}/check?expect=41`, SIGNED_OFF],
      [`${CARD(9)}/check?expect=49`, SIGNED_OFF],
    ],
  ],
  [
    "take-over",
    "signoff",
    (acts, name) => acts.takeOver(name),
    [
      [`${CARD(1)}/take`, {}],
      [`${CARD(9)}/take`, {}],
    ],
  ],
];

/**
 * An act goes to the card of the ask that was pressed, where another card holds an ask of the same id.
 *
 * Scenario: two asks of one kind and one id wait, each on a card of its own. The reader takes the same act
 * on the one that was put first, and then on the other.
 *
 * Expected behavior:
 * - the page is given a name of its own for each;
 * - each act is sent once to the card of its own ask, with that ask's id, or with the revision of that
 *   card's own brief, or of that card, and is done.
 */
test.for(ACTS)(
  "the %s goes to the card of its own ask, of two asks of one id",
  async ([, kind, act, sent]) => {
    const two = [1, 9].map((line) => waiting(line, kind, { ask: "k-1", options: OPTIONS }));
    const { reading, asked } = await read(two);
    const { acts } = factsOf(reading);
    asked.length = 0;
    const ended = [await act(acts, "1"), await act(acts, "9")];

    expect(asked.map(({ to, body }) => [to, body])).toEqual(sent);
    expect(ended).toEqual(["done", "done"]);
    expect(asksOf(reading).map(({ ask }) => ask)).toEqual(["1", "9"]);
  },
);

/**
 * An act that no ask of the page takes sends nothing, and is told as a refusal.
 *
 * Scenario: one sign-off waits. An act is taken by its id, where the page has another name for it, and it
 * is accepted, though it asks for no yes to a brief.
 *
 * Expected behavior:
 * - each ends as a refusal that says so, and none is thrown;
 * - nothing is sent.
 */
test("an act that no ask of the page takes sends nothing", async () => {
  const { reading, asked } = await read([waiting(1, "signoff")]);
  const { acts } = factsOf(reading);
  asked.length = 0;
  const ended = [await acts.signOff("k-1"), await acts.accept("1")];

  const refused = { message: "No ask of this page takes that act, so nothing was sent." };
  expect(ended).toEqual([refused, refused]);
  expect(asked).toEqual([]);
});

/**
 * An acceptance on a card that has no brief names the first revision, which the server judges.
 *
 * Scenario: an ask to accept a brief waits on a card that holds none, and the reader accepts it.
 *
 * Expected behavior:
 * - the ask is given as any other, and one command is sent, which names the revision 1.
 */
test("an acceptance on a card with no brief names the first revision", async () => {
  const { reading, asked } = await read([waiting(2, "acceptance")], { unbriefed: "c-2" });
  const { acts } = factsOf(reading);
  asked.length = 0;
  await acts.accept("2");

  expect(asksOf(reading)).toMatchObject([{ ask: "2", wants: { kind: "acceptance" } }]);
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    [`${CARD(2)}/accept`, { brief_revision: 1 }],
  ]);
});

/**
 * An act that nothing answered is sent again under its own key, once the day is read again too.
 *
 * Scenario: the reader signs off two pieces and nothing answers either. The day is read again, with the
 * sender that the page had from the first, and both are signed off again.
 *
 * Expected behavior:
 * - each is refused in the TypeScript client's words the first time, and done the second;
 * - each goes a second time under the key that it had, and the two have not one key.
 */
test("an act that nothing answered keeps its key when the day is read again", async () => {
  const send = sender();
  const before = factsOf((await read(FOUR, { send })).reading);
  const lost = serve(() => "nothing");
  const silent = [await before.acts.signOff("3"), await before.acts.signOff("4")];
  const { reading, asked } = await read(FOUR, { send });
  asked.length = 0;
  const { acts } = factsOf(reading);
  const done = [await acts.signOff("3"), await acts.signOff("4")];

  const refused = { message: "Nothing answered the call." };
  expect([silent, done]).toEqual([
    [refused, refused],
    ["done", "done"],
  ]);
  expect(asked).toEqual(lost);
  expect(new Set(lost.map(({ key }) => key)).size).toBe(2);
});
