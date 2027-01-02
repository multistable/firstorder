// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: what it reads of the server, where a piece stands, and what the page has where
// the server refuses. What the piece asks of its reader stands in `opened.test.ts`, what it tells of what
// happened in `told.test.ts`, and the command that each act is in `commands.test.ts`.
import type { AlsoPausedView, CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import type { Facts } from "../../../src/pages/piece/adapter/adapter.ts";
import type { Standing } from "../../../src/pages/piece/port.ts";
import type { Read } from "../../../src/shell/server/again.ts";
import {
  ask,
  CALLER,
  CARD,
  comment,
  CREATED,
  IN_LINE,
  line,
  ORG,
  PEOPLE,
  reading,
  type Why,
} from "../../helpers/card.ts";
import { refusalOf } from "../../helpers/envelope.ts";
import { opensPiece, read } from "../../helpers/read.ts";
import { serve } from "../../helpers/serve.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** That a card waits for an answer, in the server's words. */
const ASKED: Why = { code: "asked", says: "An ask on the card is open. It waits for an answer." };

/**
 * The page's facts are the server's, each from the endpoint that answers it.
 *
 * Scenario: a card is read whose agent asked one question that was answered and asks another, with a
 * note, a comment, one that was withdrawn, a check, and a brief of two paragraphs.
 *
 * Expected behavior:
 * - who reads is asked first, then where the log stands, then the card by its key, and after it, by its id, why it
 *   waits, its open asks, its board and its lines;
 * - the port holds what they say of the piece, and has nothing of its money, which nothing says, nor the server's
 *   sentence, which is about the very question that the page draws;
 * - what happened is told in its order, without the brief, the withdrawn comment and the question that
 *   stands at the head of the page.
 */
test("a piece is read from its card, its lines and its reader", async () => {
  const comments = [
    ...CARD.comments,
    comment("m-1", PEOPLE.jun, "Keep the last number."),
    comment("m-2", PEOPLE.jun, "Never mind.", "withdrawn"),
  ];
  const set = { check: "undo", subject: "card", stages: [], state: "not_needed" };
  const settled = ask("k-1", "question", "By day?", { settled: "answered" });
  const { port, asked } = await read(
    {
      ...CARD,
      role: "needs_person",
      comments,
      asks: [settled, ask("k-2", "question", "When?")],
      checks: [{ setter: PEOPLE.jun, set }],
    },
    [
      CREATED,
      line(2, PEOPLE.agent, "comment.added", { comment: "m-brief" }),
      line(3, PEOPLE.agent, "note.added", { text: "Reading the schema" }),
      line(4, PEOPLE.agent, "ask.put", { ask: "k-1" }),
      line(5, PEOPLE.jun, "ask.answered", { ask: "k-1", option: "day" }),
      line(6, PEOPLE.jun, "comment.added", { comment: "m-1" }),
      line(7, PEOPLE.jun, "comment.added", { comment: "m-2" }),
      line(8, PEOPLE.agent, "ask.put", { ask: "k-2" }),
      line(9, PEOPLE.agent, "turn.ended", {}),
    ],
    { why: ASKED },
  );

  expect(asked.map(({ to }) => to)).toEqual([
    "GET /v1/caller",
    `${ORG}/asks?limit=1`,
    `${ORG}/cards/PLT-28`,
    `${ORG}/cards/c-28/why`,
    `${ORG}/asks?card=c-28`,
    `${ORG}/boards/platform`,
    `${ORG}/feed?card=c-28`,
  ]);
  const jun = { kind: "person", name: "Jun Hale" };
  expect(port.piece).toEqual({
    key: "PLT-28",
    title: "Move the billing store",
    within: [{ name: "Platform" }],
    brief: {
      opens: "Move the billing service's writes.",
      rest: ["The undo is written beside it."],
    },
    owner: "Mira Okafor",
    engineer: "Jun Hale",
    standing: { kind: "said", says: undefined },
    asks: {
      kind: "question",
      ask: "k-2",
      asked: "2026-12-10T09:08:00Z",
      question: "When?",
      options: [
        { option: "night", says: "At night", recommended: true },
        { option: "day", says: "By day", recommended: false },
      ],
    },
    activity: [
      { kind: "created", at: "2026-12-10T09:01:00Z", by: "Mira Okafor" },
      { kind: "note", at: "2026-12-10T09:03:00Z", says: "Reading the schema" },
      {
        kind: "asked",
        at: "2026-12-10T09:04:00Z",
        by: { kind: "agent" },
        to: "Jun Hale",
        says: "By day?",
      },
      { kind: "answered", at: "2026-12-10T09:05:00Z", by: jun, says: "By day" },
      { kind: "comment", at: "2026-12-10T09:06:00Z", by: jun, says: "Keep the last number." },
    ],
    earlier: false,
    traced: false,
    checks: [{ check: "undo", stands: "not needed" }],
  });
});

/**
 * The frame's facts are the organisation's, as the server says them to whoever reads the page.
 *
 * Scenario: a card is read in an organisation that gave its name and its zone, then in one that gave
 * neither, whose zone is the program's own.
 *
 * Expected behavior:
 * - the first is called by its name, and its instants are said in its zone;
 * - the second is called by its id, in UTC;
 * - each page is Jun Hale's.
 */
test("the frame says the organisation's name and zone, or its id and UTC", async () => {
  const given = [];
  for (const organisation of [
    { id: "quillmoor", name: "Quillmoor", zone: "Europe/Lisbon" },
    { id: "quillmoor", zone: "UTC" },
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each organisation has a server of its own
    const { port } = await read(CARD, [CREATED], { caller: { ...CALLER, organisation } });
    given.push([port.organisation, port.zone, port.reader]);
  }

  expect(given).toEqual([
    ["Quillmoor", "Europe/Lisbon", "Jun Hale"],
    ["quillmoor", "UTC", "Jun Hale"],
  ]);
});

/** Returns that somebody paused the card by the page, at as many minutes after 09:00 as given. */
function pause(by: string, minute: number): AlsoPausedView {
  return { by, via: "page", at: `2026-12-10T09:0${String(minute)}:00Z` };
}

/** Returns where a piece stands that a Jun Hale paused, who is the page's reader or is not. */
function paused(you: boolean): Standing {
  return { kind: "paused", by: { name: "Jun Hale", you }, at: "2026-12-10T09:03:00Z", also: [] };
}

/** What the server says of a card that stands paused. */
const PAUSED: Why = {
  code: "paused",
  says: "The card is paused. A resume lets agents work on it.",
};

/**
 * The page is its reader's, whom the server alone names: by their actor, and by the name that the policy gives.
 *
 * Scenario: a piece that Jun Hale paused is read by them, by another person of their name, and by Mira
 * Okafor, whom the server gives no name, as of a person whom the policy in force does not list.
 *
 * Expected behavior:
 * - the first is told that they paused it, and the others that Jun Hale did;
 * - the page names its reader as the server does, or else by their address.
 */
test("the page is drawn for whoever the server says that reads it", async () => {
  const { name: _name, ...unlisted } = CALLER;
  const given = [];
  for (const caller of [
    CALLER,
    { ...CALLER, actor: PEOPLE.namesake },
    { ...unlisted, actor: PEOPLE.mira, address: "mira@quillmoor.example" },
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reader has a server of their own
    const { port } = await read({ ...CARD, paused: pause(PEOPLE.jun, 3) }, [], {
      caller,
      why: PAUSED,
    });
    given.push([port.reader, port.piece.standing]);
  }

  expect(given).toEqual([
    ["Jun Hale", paused(true)],
    ["Jun Hale", paused(false)],
    ["mira@quillmoor.example", paused(false)],
  ]);
});

/** What a card holds beside what `CARD` does. */
type Held = Partial<CardView>;

/** Returns a card that a person holds. */
function taken(actor: string): Held {
  return { holder: { who: "person", actor } as CardView["holder"] };
}

/** A card that closed with an answer, and the line that says it. */
const CLOSED: Held = { role: "done", closed: { at: "2026-12-10T09:06:00Z", how: "answer" } };
const ANSWER = line(6, PEOPLE.agent, "card.closed", { how: "answer", words: "Two settled late." });

/** The lines of a card that Mira paused first and Tomás after her, and that Jun gave a tag of no effect since. */
const TAGGED: readonly FeedItem[] = [
  line(2, PEOPLE.mira, "tag.added", { tag: "paused", plain: false }),
  line(4, PEOPLE.tomas, "tag.added", { tag: "paused", plain: false }),
  line(5, PEOPLE.jun, "tag.added", { tag: "billing", plain: true }),
];

/** How a piece stands that has a signed board: by which code the server says it, what its card holds, and how the page is to say that it stands. Each card's role is that of another standing, which the page is not to go by. */
const STANDS: readonly (readonly [string, string, Held, readonly FeedItem[], Standing])[] = [
  ["is in line", "in_line", { role: "needs_person" }, [], { kind: "waiting" }],
  ["its reader paused", "paused", { paused: pause(PEOPLE.jun, 3) }, [], paused(true)],
  [
    "another of their name paused",
    "paused",
    { paused: pause(PEOPLE.namesake, 3) },
    [],
    paused(false),
  ],
  [
    "two people paused, the first before the last line of a tag",
    "paused",
    { paused: { ...pause(PEOPLE.mira, 2), also: [pause(PEOPLE.tomas, 4)] } },
    TAGGED,
    {
      kind: "paused",
      by: { name: "Mira Okafor", you: false },
      at: "2026-12-10T09:02:00Z",
      also: [{ by: { name: "Tomás Reyes", you: false }, at: "2026-12-10T09:04:00Z" }],
    },
  ],
  ["its reader took over", "taken", taken(PEOPLE.jun), [], { kind: "taken-over" }],
  [
    "closed with an answer",
    "closed",
    CLOSED,
    [ANSWER],
    { kind: "answered", at: "2026-12-10T09:06:00Z", answer: "Two settled late.", evidence: [] },
  ],
];

/**
 * Where a piece stands is the server's to say, and the page draws it as its board does where it has one.
 *
 * Scenario: a card is read in each of the four ways that a signed board draws: in line, though its role is to wait
 * on a person; paused by its reader, by another of their name, and by two people, where a tag of no effect was added
 * since by a third; taken over by its reader; and closed with an answer.
 *
 * Expected behavior:
 * - each stands as its board draws it, with its instant and who did it;
 * - the one that two paused is said to be paused by the first of them, and by the other too.
 */
test.for(STANDS)(
  "a piece that %s is drawn as its board",
  async ([, code, holds, lines, stands]) => {
    const { port } = await read({ ...CARD, ...holds }, lines, { why: { code, says: "It waits." } });

    expect(port.piece.standing).toEqual(stands);
  },
);

/** That no comment brings an agent to a piece. */
const QUIET = { quiet: true };

/** How a piece stands that no signed board draws, though its card looks like one that a board does: by which code the server says it, and what its card holds; and that no comment brings an agent to it, where that is so. */
const SAID: readonly (readonly [string, string, Held, readonly FeedItem[], object?])[] = [
  ["an agent works on", "at_work", { role: "working" }, []],
  ["has no slot to start in, and whose role is to wait to start", "no_room", {}, []],
  ["another tag holds", "held_by_tag", { tags: [{ tag: "quarantined", plain: false }] }, []],
  [
    "the program paused by itself",
    "paused",
    { paused: { ...pause("a-program", 3), via: "engine" } },
    [],
  ],
  ["another person holds", "taken", taken(PEOPLE.mira), []],
  ["waits for an answer", "asked", { role: "needs_person" }, []],
  [
    "closed with nothing done",
    "closed",
    { closed: { at: ANSWER.at ?? "", how: "not_planned" } },
    [],
    QUIET,
  ],
  ["closed with an answer that the reader may not read", "closed", CLOSED, [], QUIET],
  ["waits for a sign-off", "awaits_signoff", {}, [], QUIET],
  ["waits to land", "landing", {}, [], QUIET],
  ["was put to a person", "put_to_a_person", { role: "needs_person" }, [], QUIET],
  ["stands as a newer server alone says", "dreaming", {}, []],
];

/**
 * Of a piece that stands as no signed board draws, the page has the server's own sentence, and no word of its own.
 *
 * Scenario: a card is read in each of twelve such ways, by eleven codes, each with the one sentence that the server
 * wrote of it: some of the cards hold what a board draws of another standing, as the role of one that waits to start.
 *
 * Expected behavior:
 * - each page has the sentence as it came; and of a piece that is closed, that waits for a sign-off, that waits to
 *   land or that was put to a person, that no comment brings an agent to it.
 */
test.for(SAID)("a piece that %s is said in the server's words", async (given) => {
  const [, code, holds, lines, isQuiet = {}] = given;
  const says = "The server says this of it.";
  const { port } = await read({ ...CARD, ...holds }, lines, { why: { code, says } });

  expect(port.piece.standing).toEqual({ kind: "said", says, ...isQuiet });
});

/** Returns a refusal as the server writes one, by its code, and as the page draws it. */
function refusal(code: string, retryable = false): { envelope: object; drawn: object } {
  const drawn = { code, class: "not_found", message: "No card has this key.", retryable };
  return { envelope: refusalOf(drawn), drawn };
}

/** Returns what answers one call with this, and no other. */
function only(call: string, answer: object): (to: string) => object | undefined {
  return (to) => (to === call ? answer : undefined);
}

/** Reads the page of a piece where the server refuses one call so. */
async function readWhere(call: string, refused: object): Promise<Read<Facts>> {
  serve(reading(CARD, [CREATED], { instead: only(call, refused) }));
  const { calls } = opensPiece();
  await calls.who();
  return calls.whole();
}

/** What the page has of its reader. */
const FRAME = { organisation: "Quillmoor", reader: "Jun Hale", zone: "UTC" };

/**
 * A piece that is not there is a fact of its page, in the server's words, and no fault of the connection.
 *
 * Scenario: the server refuses the card, since none has the key, and since a newer server wrote on it.
 *
 * Expected behavior:
 * - the page is read, and has that refusal as it was written and nothing of a piece, with the place that the log had,
 *   so that it is read again once something is written;
 * - it is given no reading that failed, of which the page would say that the server is out of reach.
 */
test.for(["no_card", "newer_card"])("a card that is refused with %s is told so", async (code) => {
  const { envelope, drawn } = refusal(code);

  await expect(readWhere(`${ORG}/cards/PLT-28`, envelope)).resolves.toEqual({
    kind: "read",
    facts: { ...FRAME, refused: drawn },
    place: 40,
  });
});

/** The calls that a reading needs, each of which ends it where it is refused. */
const NEEDED = [`${ORG}/asks?limit=1`, `${ORG}/asks?card=c-28`, `${ORG}/feed?card=c-28`];

/** The calls that a reading stands without, where the server refuses them for what they ask. */
const SPARED = [`${ORG}/cards/c-28/why`, `${ORG}/boards/platform`];

/**
 * A call that fails for a while ends the reading, so that the page keeps what it has.
 *
 * Scenario: the server refuses one call of the reading, each in its turn, since it is busy, which is worth trying
 * again; and the sign-in is over as the card is read.
 *
 * Expected behavior:
 * - each reading is refused, in the server's words, and gives no facts.
 */
test("a server that is busy gives no page", async () => {
  const busy = refusal("busy", true);
  const over = refusal("not_signed_in");
  const card = `${ORG}/cards/PLT-28`;
  const calls = [card, ...NEEDED, ...SPARED];
  const given = [await readWhere(card, over.envelope)];
  for (const call of calls) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    given.push(await readWhere(call, busy.envelope));
  }

  expect(given).toEqual([
    { kind: "refused", refused: over.drawn },
    ...calls.map(() => ({ kind: "refused", refused: busy.drawn })),
  ]);
});

/**
 * Where the server refuses to say why a card waits, or to show its board, that alone is left out.
 *
 * Scenario: a card that is in line is read where neither is refused, then where the one is, then the other.
 *
 * Expected behavior:
 * - the first page has the sentence and the board's name;
 * - the second has no sentence, and everything else of the first but what the sentence says;
 * - the third has nothing that holds the piece, and everything else of the first.
 */
test("a refusal of why, or of the board, leaves out that alone", async () => {
  const pieces = [];
  for (const call of ["", ...SPARED]) {
    const instead = only(call, refusal("not_permitted").envelope);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { port } = await read(CARD, [CREATED], { instead });
    pieces.push(port.piece);
  }
  const [whole, unsaid, unheld] = pieces;

  expect(whole).toMatchObject({
    within: [{ name: "Platform" }],
    standing: { kind: "waiting" },
    activity: [{ kind: "created" }, { kind: "unstarted", says: IN_LINE.says }],
  });
  expect(unsaid).toEqual({
    ...whole,
    standing: { kind: "said", says: undefined },
    activity: whole?.activity.slice(0, 1),
  });
  expect(unheld).toEqual({ ...whole, within: [] });
});

/** The line by which Mira gave a card the tag that holds it. */
const PUT_IT = line(4, PEOPLE.mira, "tag.added", { tag: "legal", plain: false });

/** The lines of a card that Jun gave that tag, and Mira after it was taken off; and a tag of no effect since. */
const PUT_ON: readonly FeedItem[] = [
  line(2, PEOPLE.jun, "tag.added", { tag: "legal", plain: false }),
  line(3, PEOPLE.jun, "tag.removed", { tag: "legal" }),
  PUT_IT,
  line(5, PEOPLE.jun, "tag.added", { tag: "billing", plain: true }),
];

/**
 * A piece that a tag holds says which tag, and who put it on and when, where the server tells that of a person.
 *
 * Scenario: the server says that the tag `legal` holds a card, whose lines tell who put it on last; who put it on, by
 * an agent's door; and nothing of it, as to a guest.
 *
 * Expected behavior:
 * - the first says the tag, with whoever put it on last and when;
 * - the others have the server's own sentence.
 */
test("a piece that a tag holds says who put it on, where that is told", async () => {
  const says = 'The tag "legal" keeps agents off the card.';
  const why: Why = { code: "held_by_tag", says, policy: { key: "legal", number: 3 } };
  const stood = [];
  for (const lines of [PUT_ON, [{ ...PUT_IT, via: "engine" }], []]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { port } = await read(CARD, lines, { why });
    stood.push(port.piece.standing);
  }

  expect(stood).toEqual([
    {
      kind: "held",
      tag: "legal",
      by: { name: "Mira Okafor", you: false },
      at: "2026-12-10T09:04:00Z",
    },
    { kind: "said", says },
    { kind: "said", says },
  ]);
});
