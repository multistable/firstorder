// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: what it reads of the server, and the command that each act is.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { PiecePort, Standing } from "../../src/pages/piece/port.ts";
import {
  ask,
  type Asked,
  CARD,
  comment,
  CREATED,
  inTurn,
  lacking,
  line,
  PEOPLE,
  reading,
  REFUSED,
} from "../helpers/card.ts";
import { serve } from "../helpers/serve.ts";

const CREDENTIALS = { url: "http://127.0.0.1:1", token: "t" };
const AT = { org: "quillmoor", piece: "PLT-28", now: "2026-12-10T14:20:00Z" };

/** The card was not drawn, where the test reads its port. */
class NotDrawn extends Error {}

/** Reads a card with its lines, and returns its port, what was asked, and the lacking acts that were called. */
async function read(
  card: CardView,
  lines: readonly FeedItem[],
  given: Parameters<typeof reading>[2] = {},
): Promise<{ port: PiecePort; asked: Asked[]; called: string[] }> {
  const asked = serve(reading(card, lines, given));
  const called: string[] = [];
  const piece = await pieceOf(CREDENTIALS, AT, lacking(called));
  if (piece.kind !== "drawn") {
    throw new NotDrawn(piece.kind);
  }
  return { port: piece.port, asked, called };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

/**
 * The page's facts are the server's, each from the endpoint that answers it.
 *
 * Scenario: a card is read whose agent asked one question that was answered and asks another, with a
 * note, a comment, one that was withdrawn, a check, and a brief of two paragraphs.
 *
 * Expected behavior:
 * - the card is read by its key, and its lines and the settings after it;
 * - the port holds what they say of the piece;
 * - what happened is told in its order, without the brief, the withdrawn comment and the open question.
 */
test("a piece is read from its card, its lines and the settings", async () => {
  const comments = [
    ...CARD.comments,
    comment("m-1", PEOPLE.jun, "Keep the last number."),
    comment("m-2", PEOPLE.jun, "Never mind.", "withdrawn"),
  ];
  const set = { check: "undo", subject: "card", stages: [], state: "not_needed" };
  const { port, asked } = await read(
    {
      ...CARD,
      role: "needs_person",
      comments,
      asks: [ask("k-1", "question", "By day?", "answered"), ask("k-2", "question", "When?")],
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
  );

  expect(asked.map(({ to }) => to)).toEqual([
    "GET /v1/orgs/quillmoor/cards/PLT-28",
    "GET /v1/orgs/quillmoor/settings",
    "GET /v1/orgs/quillmoor/feed?card=c-28",
  ]);
  expect(port.piece).toEqual({
    key: "PLT-28",
    title: "Move the billing store",
    within: [{ name: "Platform", href: "#platform" }],
    brief: {
      opens: "Move the billing service's writes.",
      rest: "The undo is written beside it.",
    },
    owner: "Mira Okafor",
    engineer: "Jun Hale",
    spend: 110,
    limit: 120,
    standing: {
      kind: "question",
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
      { kind: "asked", at: "2026-12-10T09:04:00Z", to: "Jun Hale", says: "By day?" },
      {
        kind: "answered",
        at: "2026-12-10T09:05:00Z",
        by: "Jun Hale",
        says: "By day",
        reached: "2026-12-10T09:30:00Z",
      },
      {
        kind: "comment",
        at: "2026-12-10T09:06:00Z",
        by: "Jun Hale",
        says: "Keep the last number.",
      },
    ],
    earlier: false,
    traced: false,
    checks: [{ check: "undo", stands: "not needed" }],
  });
});

/**
 * The frame's facts are the organisation's, as its settings say them.
 *
 * Scenario: a card is read in an organisation that gave its name and its zone, then in one that gave
 * neither.
 *
 * Expected behavior:
 * - the first is called by its name, and its instants are said in its zone;
 * - the second is called by its id, in UTC;
 * - each page is Jun Hale's, read at the instant given.
 */
test("the frame says the organisation's name and zone, or its id and UTC", async () => {
  const given = [];
  for (const spec of [{ name: "Quillmoor", zone: "Europe/Lisbon" }, {}]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each organisation has a server of its own
    const { port } = await read(CARD, [CREATED], { spec });
    given.push([port.organisation, port.zone, port.reader, port.now]);
  }

  expect(given).toEqual([
    ["Quillmoor", "Europe/Lisbon", "Jun Hale", "2026-12-10T14:20:00Z"],
    ["quillmoor", "UTC", "Jun Hale", "2026-12-10T14:20:00Z"],
  ]);
});

/** How each card stands: what it holds beside `CARD`, its lines, and how the page is to say that it stands. */
const STANDS: readonly (readonly [string, Partial<CardView>, readonly FeedItem[], Standing])[] = [
  ["waits to start", {}, [CREATED], { kind: "waiting" }],
  [
    "waits for its brief to be accepted",
    { role: "waiting_for_yes", asks: [ask("k-1", "acceptance", "It is small.")] },
    [line(2, PEOPLE.agent, "ask.put", { ask: "k-1" })],
    { kind: "brief", asked: "2026-12-10T09:02:00Z", why: "It is small." },
  ],
  [
    "is paused",
    { tags: [{ tag: "paused", plain: false }] },
    [line(3, PEOPLE.mira, "tag.added", { tag: "paused", plain: false })],
    { kind: "paused", by: "Mira Okafor", at: "2026-12-10T09:03:00Z" },
  ],
  [
    "is stopped, and paused too",
    { tags: ["paused", "quarantined"].map((tag) => ({ tag, plain: false })) },
    [
      line(3, PEOPLE.mira, "tag.added", { tag: "paused", plain: false }),
      line(4, PEOPLE.agent, "tag.added", { tag: "quarantined", plain: false }),
    ],
    {
      kind: "quarantined",
      at: "2026-12-10T09:04:00Z",
      why: "It opened a connection that its brief does not name.",
    },
  ],
  [
    "was taken over by the reader",
    { holder: { who: "person", actor: PEOPLE.jun } as CardView["holder"] },
    [line(5, PEOPLE.jun, "card.taken")],
    { kind: "taken-over" },
  ],
  [
    "closed with an answer",
    { role: "done", closed: { at: "2026-12-10T09:06:00Z", how: "answer" } },
    [line(6, PEOPLE.agent, "card.closed", { how: "answer", words: "Two settled late." })],
    {
      kind: "answered",
      at: "2026-12-10T09:06:00Z",
      answer: "Two settled late.",
      evidence: ["queries/refunds.sql"],
    },
  ],
];

/**
 * Where a piece stands is read from its card, and from the lines that brought it there.
 *
 * Scenario: a card is read in each way that a signed board draws, but the question.
 *
 * Expected behavior:
 * - each stands as its board draws it, with the instant of its line and the name of who did it.
 */
test.for(STANDS)("a piece that %s stands so", async ([, holds, lines, standing]) => {
  const { port } = await read({ ...CARD, ...holds }, lines);

  expect(port.piece.standing).toEqual(standing);
});

/**
 * A tag that holds a piece is told among what happened to it, and no other tag is.
 *
 * Scenario: a card is made, then given the tag `billing`, then paused, then stopped, a line for each.
 *
 * Expected behavior:
 * - that it was paused is told with its instant and who did it, and that it was stopped with its instant;
 * - `billing` is not told, since no signed board draws such a line.
 */
test("a tag that holds a piece is told among what happened", async () => {
  const tags = [
    { tag: "billing", plain: true },
    { tag: "paused", plain: false },
    { tag: "quarantined", plain: false },
  ];
  const { port } = await read({ ...CARD, tags }, [
    CREATED,
    line(2, PEOPLE.mira, "tag.added", { tag: "billing", plain: true }),
    line(3, PEOPLE.mira, "tag.added", { tag: "paused", plain: false }),
    line(4, PEOPLE.agent, "tag.added", { tag: "quarantined", plain: false }),
  ]);

  expect(port.piece.activity).toEqual([
    { kind: "created", at: "2026-12-10T09:01:00Z", by: "Mira Okafor" },
    { kind: "paused", at: "2026-12-10T09:03:00Z", by: "Mira Okafor" },
    { kind: "quarantined", at: "2026-12-10T09:04:00Z" },
  ]);
});

/**
 * A piece that stands in a way that no signed board draws gives no port.
 *
 * Scenario: four cards are read: one at work, one that another person holds, one whose question waits
 * for another person, and one that closed with nothing done.
 *
 * Expected behavior:
 * - each is said to be undrawn, and none is drawn as something else.
 */
test("a piece that no signed board draws gives no port", async () => {
  const others: Partial<CardView>[] = [
    { role: "working" },
    { holder: { who: "person", actor: PEOPLE.mira } as CardView["holder"] },
    { role: "needs_person", asks: [{ ...ask("k-1", "question", "When?"), to: "reporter" }] },
    { role: "dropped", closed: { at: "2026-12-10T09:06:00Z", how: "not_planned" } },
  ];
  const given = [];
  for (const holds of others) {
    serve(reading({ ...CARD, ...holds }, [line(2, PEOPLE.agent, "ask.put", { ask: "k-1" })]));
    // oxlint-disable-next-line eslint/no-await-in-loop -- each card has a server of its own
    given.push(await pieceOf(CREDENTIALS, AT, lacking()));
  }

  expect(given).toEqual(others.map(() => ({ kind: "undrawn" })));
});

/**
 * A long log is read to its end, a page at a time, and the page draws its last six lines.
 *
 * Scenario: a card has eight notes, which the feed answers in two pages.
 *
 * Expected behavior:
 * - the second page is asked for after the end of the first;
 * - six are drawn, the last five notes and that no agent started it, and more stand earlier.
 */
test("a long log is read a page at a time", async () => {
  const notes = Array.from({ length: 8 }, (_, at) =>
    line(at + 1, PEOPLE.agent, "note.added", { text: `Note ${String(at + 1)}` }),
  );
  const { port, asked } = await read(CARD, notes, { most: 5 });

  expect(asked.at(-1)?.to).toBe("GET /v1/orgs/quillmoor/feed?after=5&card=c-28");
  expect(port.piece.activity).toEqual([
    { kind: "note", at: "2026-12-10T09:04:00Z", says: "Note 4" },
    { kind: "note", at: "2026-12-10T09:05:00Z", says: "Note 5" },
    { kind: "note", at: "2026-12-10T09:06:00Z", says: "Note 6" },
    { kind: "note", at: "2026-12-10T09:07:00Z", says: "Note 7" },
    { kind: "note", at: "2026-12-10T09:08:00Z", says: "Note 8" },
    { kind: "unstarted" },
  ]);
  expect(port.piece.earlier).toBe(true);
});

/**
 * Each act is one command of the client's, and those that the server does not answer send none.
 *
 * Scenario: every act of the port is taken once, on a card whose question waits for the reader; Close
 * twice, with a reason and with none.
 *
 * Expected behavior:
 * - each sends its own command about the card, with what it was given, and says that it was done;
 * - a comment carries an id of its own, the command's key; each command has a key of its own;
 * - Pause, Resume and Clear send nothing: they are what the adapter was given.
 */
test("each act is one command of its own", async () => {
  const { port, asked, called } = await read(
    { ...CARD, role: "needs_person", asks: [ask("k-2", "question", "When?")] },
    [line(8, PEOPLE.agent, "ask.put", { ask: "k-2" })],
  );
  const { acts } = port;
  asked.length = 0;
  const ended = await Promise.all([
    acts.answer("night"),
    acts.accept(),
    acts.takeOver(),
    acts.handBack(),
    acts.close("Not needed"),
    acts.close(""),
    acts.reopen("It came back"),
    acts.comment("Mind the lag"),
    acts.askForChanges("Say the undo"),
    acts.pause(),
    acts.resume(),
    acts.clear(),
  ]);

  expect(ended).toEqual(Array.from({ length: 12 }, () => "done"));
  const card = "POST /v1/orgs/quillmoor/cards/c-28";
  const keys = asked.map(({ key }) => key);
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    [`${card}/answer`, { ask: "k-2", option: "night" }],
    [`${card}/accept`, { brief_revision: 3 }],
    [`${card}/take`, {}],
    [`${card}/hand-back`, {}],
    [`${card}/close`, { how: "not_planned", words: "Not needed" }],
    [`${card}/close`, { how: "not_planned" }],
    [`${card}/reopen`, { reason: "It came back" }],
    [`${card}/comment`, { comment: keys[7], body: "Mind the lag" }],
    [`${card}/comment`, { comment: keys[8], body: "Say the undo" }],
  ]);
  expect(new Set(keys).size).toBe(9);
  expect(called).toEqual(["pause", "resume", "clear"]);
  expect(acts.restart).toBeUndefined();
});

/**
 * A refusal is given as the server wrote it, and a call that nothing answers in the client's words.
 *
 * Scenario: a card is taken over three times: nothing answers the first, the second is refused, and the
 * third is refused again; then the card itself cannot be read, once refused and once not answered.
 *
 * Expected behavior:
 * - the refusals have the server's message, code, class and mend, not a word changed;
 * - what was not answered says so, and nothing thrown reaches the page;
 * - the act that was not answered is sent again under the same key, and one that was answered is not.
 */
test("a refusal is the server's own, and a call with no answer keeps its key", async () => {
  const { port } = await read(CARD, [CREATED]);
  const asked = serve(inTurn("nothing", REFUSED, REFUSED, REFUSED, "nothing"));
  const ended = [
    await port.acts.takeOver(),
    await port.acts.takeOver(),
    await port.acts.takeOver(),
    await pieceOf(CREDENTIALS, AT, lacking()),
    await pieceOf(CREDENTIALS, AT, lacking()),
  ];

  const refused = {
    message: "A hold on the card stops it.",
    code: "held",
    class: "conflict",
    retryable: false,
    fix: "Clear the hold first.",
  };
  const silent = { message: "Nothing answered the call." };
  expect(ended).toEqual([
    silent,
    refused,
    refused,
    { kind: "refused", refused },
    { kind: "refused", refused: silent },
  ]);
  const [first, second, third] = asked.map(({ key }) => key);
  expect(second).toBe(first);
  expect(third).not.toBe(second);
});
