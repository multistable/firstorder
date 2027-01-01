// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: what it reads of the server, and where a piece stands. What it tells of
// what happened stands in `told.test.ts`, and the command that each act is in `commands.test.ts`.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { afterEach, expect, test, vi } from "vitest";

import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { Asking, Piece, Standing } from "../../src/pages/piece/port.ts";
import { sender } from "../../src/shell/calls.ts";
import {
  ask,
  CALLER,
  CARD,
  comment,
  CREATED,
  lacking,
  line,
  PEOPLE,
  reading,
} from "../helpers/card.ts";
import { AT, CREDENTIALS, read } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Who the page says wrote Jun Hale's lines. */
const JUN = { kind: "person", name: "Jun Hale" };

/** How the page tells the comment that Jun Hale left standing. */
const KEPT = {
  kind: "comment",
  at: "2026-12-10T09:06:00Z",
  by: JUN,
  says: "Keep the last number.",
  reached: false,
};

/**
 * The page's facts are the server's, each from the endpoint that answers it.
 *
 * Scenario: a card is read whose agent asked one question that was answered and asks another, with a
 * note, a comment, one that was withdrawn, a check, and a brief of two paragraphs.
 *
 * Expected behavior:
 * - the card is read by its key, and after it its lines, and who reads it;
 * - the port holds what they say of the piece;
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
  );

  expect(asked.map(({ to }) => to)).toEqual([
    "GET /v1/orgs/quillmoor/cards/PLT-28",
    "GET /v1/caller",
    "GET /v1/orgs/quillmoor/feed?card=c-28",
  ]);
  expect(port.piece).toEqual({
    key: "PLT-28",
    title: "Move the billing store",
    within: [{ name: "Platform", href: "#platform" }],
    brief: {
      opens: "Move the billing service's writes.",
      rest: ["The undo is written beside it."],
    },
    owner: "Mira Okafor",
    engineer: "Jun Hale",
    money: { spend: 110, limit: 120 },
    standing: { kind: "said" },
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
      {
        kind: "answered",
        at: "2026-12-10T09:05:00Z",
        by: JUN,
        says: "By day",
        reached: "2026-12-10T09:30:00Z",
      },
      KEPT,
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
 * - each page is Jun Hale's, read at the instant given.
 */
test("the frame says the organisation's name and zone, or its id and UTC", async () => {
  const given = [];
  for (const organisation of [
    { id: "quillmoor", name: "Quillmoor", zone: "Europe/Lisbon" },
    { id: "quillmoor", zone: "UTC" },
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each organisation has a server of its own
    const { port } = await read(CARD, [CREATED], { caller: { ...CALLER, organisation } });
    given.push([port.organisation, port.zone, port.reader, port.now]);
  }

  expect(given).toEqual([
    ["Quillmoor", "Europe/Lisbon", "Jun Hale", "2026-12-10T14:20:00Z"],
    ["quillmoor", "UTC", "Jun Hale", "2026-12-10T14:20:00Z"],
  ]);
});

/** Returns where a piece stands that a Jun Hale paused, who is the page's reader or is not. */
function paused(you: boolean): Standing {
  return { kind: "paused", by: { name: "Jun Hale", you }, at: "2026-12-10T09:03:00Z" };
}

/**
 * The page is its reader's, whom the server alone names: by their actor, and by the name that the policy gives.
 *
 * Scenario: a piece that Jun Hale paused is read by them, by another person of their name, and by Mira
 * Okafor, whom the server gives no name, as of a person whom the policy in force does not list.
 *
 * Expected behavior:
 * - the first is told that they paused it, and the others that Jun Hale did;
 * - the page names its reader as the server does, or else as it names any other actor.
 */
test("the page is drawn for whoever the server says that reads it", async () => {
  const tag = { tag: "paused", plain: false };
  const { name: _name, ...unlisted } = CALLER;
  const given = [];
  for (const caller of [
    CALLER,
    { ...CALLER, actor: PEOPLE.namesake },
    { ...unlisted, actor: PEOPLE.mira },
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reader has a server of their own
    const { port } = await read({ ...CARD, tags: [tag] }, [line(3, PEOPLE.jun, "tag.added", tag)], {
      caller,
    });
    given.push([port.reader, port.piece.standing]);
  }

  expect(given).toEqual([
    ["Jun Hale", paused(true)],
    ["Jun Hale", paused(false)],
    ["Mira Okafor", paused(false)],
  ]);
});

/** What a card holds beside what `CARD` does, and its lines. */
type Held = readonly [holds: Partial<CardView>, lines: readonly FeedItem[]];

/** An ask to accept the brief, that nobody settled, and the line that put it. */
const ACCEPTANCE = [ask("k-1", "acceptance", "It is small.")];
const ASKED = line(2, PEOPLE.agent, "ask.put", { ask: "k-1" });

/** How the page says that a question waits which was put with `ASKED`. */
const ASKS: Asking = {
  kind: "question",
  ask: "k-1",
  asked: "2026-12-10T09:02:00Z",
  question: "When?",
  options: [
    { option: "night", says: "At night", recommended: true },
    { option: "day", says: "By day", recommended: false },
  ],
};

/** Returns a card that a person paused, with its lines. */
function pausedBy(actor: string): Held {
  const tag = { tag: "paused", plain: false };
  return [{ tags: [tag] }, [line(3, actor, "tag.added", tag)]];
}

/** How each card stands: what it holds, and how the page is to say that it stands. */
const STANDS: readonly (readonly [string, Held, Asking | Standing])[] = [
  ["waits to start", [{}, [CREATED]], { kind: "waiting" }],
  [
    "waits for its brief to be accepted",
    [{ role: "waiting_for_yes", asks: ACCEPTANCE }, [ASKED]],
    { kind: "brief", ask: "k-1", asked: "2026-12-10T09:02:00Z", why: "It is small." },
  ],
  [
    "waits for its brief to be accepted anew, after a yes",
    [
      { role: "waiting_for_yes", asks: ACCEPTANCE },
      [line(2, PEOPLE.jun, "card.accepted"), line(3, PEOPLE.agent, "ask.put", { ask: "k-1" })],
    ],
    { kind: "brief", ask: "k-1", asked: "2026-12-10T09:03:00Z", why: "It is small." },
  ],
  [
    "was accepted, and waits to start",
    [{ role: "waiting_to_start", asks: ACCEPTANCE }, [ASKED, line(3, PEOPLE.jun, "card.accepted")]],
    { kind: "waiting" },
  ],
  [
    "rests on a question",
    [{ role: "working", asks: [ask("k-1", "question", "When?")] }, [ASKED]],
    ASKS,
  ],
  [
    "waits on a person, whose question says that it blocks nothing",
    [
      { role: "needs_person", asks: [ask("k-1", "question", "When?", { blocking: false })] },
      [ASKED],
    ],
    ASKS,
  ],
  [
    "waits to start, beside a question that blocks nothing",
    [{ asks: [ask("k-1", "question", "When?", { blocking: false })] }, [ASKED]],
    { kind: "waiting" },
  ],
  [
    "is paused by another",
    pausedBy(PEOPLE.mira),
    { kind: "paused", by: { name: "Mira Okafor", you: false }, at: "2026-12-10T09:03:00Z" },
  ],
  ["is paused by its reader", pausedBy(PEOPLE.jun), paused(true)],
  ["is paused by another of its reader's name", pausedBy(PEOPLE.namesake), paused(false)],
  [
    "is put aside by its reader, and paused by another too",
    [
      { tags: ["paused", "quarantined"].map((tag) => ({ tag, plain: false })) },
      [
        line(3, PEOPLE.mira, "tag.added", { tag: "paused", plain: false }),
        line(4, PEOPLE.jun, "tag.added", { tag: "quarantined", plain: false }),
      ],
    ],
    { kind: "said", says: undefined },
  ],
  [
    "was taken over by the reader",
    [
      { holder: { who: "person", actor: PEOPLE.jun } as CardView["holder"] },
      [line(5, PEOPLE.jun, "card.taken")],
    ],
    { kind: "taken-over" },
  ],
  [
    "closed with an answer",
    [
      { role: "done", closed: { at: "2026-12-10T09:06:00Z", how: "answer" } },
      [line(6, PEOPLE.agent, "card.closed", { how: "answer", words: "Two settled late." })],
    ],
    {
      kind: "answered",
      at: "2026-12-10T09:06:00Z",
      answer: "Two settled late.",
      evidence: ["queries/refunds.sql"],
    },
  ],
];

/** Returns what a piece asks of its reader, or else where it stands. */
function waitsOn({ asks, standing }: Piece): Asking | Standing {
  return asks ?? standing;
}

/**
 * Where a piece stands is read from its card, and from the lines that brought it there.
 *
 * Scenario: a card is read in each way that a signed board draws; with an ask to accept that stands
 * open before a yes and after one; with a question that the piece rests on and one that it does not;
 * and paused by its reader, by another person, and by another of the reader's name.
 *
 * Expected behavior:
 * - each stands as its board draws it, with the instant of its line and who did it;
 * - the brief waits only for a yes that no line gives after the ask, and a question stands only where
 *   the piece rests on it.
 */
test.for(STANDS)("a piece that %s stands so", async ([, [holds, lines], standing]) => {
  const { port } = await read({ ...CARD, ...holds }, lines);

  expect(waitsOn(port.piece)).toEqual(standing);
});

/** The cards that give no port, each with what it holds: those that an agent works on, whose turn the server tells no person of whole, and those that stand as no signed board draws. */
const UNDRAWN: readonly (readonly [string, Held])[] = [
  ["is worked on", [{ role: "working" }, [CREATED]]],
  [
    "is worked on beside a question that blocks nothing",
    [{ role: "working", asks: [ask("k-1", "question", "When?", { blocking: false })] }, [ASKED]],
  ],
  [
    "is worked on since its brief was accepted",
    [{ role: "working", asks: ACCEPTANCE }, [ASKED, line(3, PEOPLE.jun, "card.accepted")]],
  ],
  [
    "was accepted, and has not moved since",
    [{ role: "waiting_for_yes", asks: ACCEPTANCE }, [ASKED, line(3, PEOPLE.jun, "card.accepted")]],
  ],
  [
    "is held by another person",
    [{ holder: { who: "person", actor: PEOPLE.mira } as CardView["holder"] }, [CREATED]],
  ],
  [
    "waits for another person's answer",
    [
      { role: "needs_person", asks: [ask("k-1", "question", "When?", { to: "reporter" })] },
      [ASKED],
    ],
  ],
  [
    "closed with nothing done",
    [{ role: "dropped", closed: { at: "2026-12-10T09:06:00Z", how: "not_planned" } }, [CREATED]],
  ],
];

/**
 * A piece gives no port where the server does not say whole how it stands, and where no signed board draws
 * how it does.
 *
 * Scenario: a card is read that an agent works on, also beside a question that blocks nothing and after
 * a yes: signed boards draw an agent at work, and no endpoint tells a person how its turn stands. Then
 * cards are read that no signed board draws: one accepted and not yet moved; one that another person
 * holds; one whose question waits for another; and one that closed with nothing done.
 *
 * Expected behavior:
 * - each is said to be undrawn, and none is drawn as something else, nor a fact of it made up.
 */
test.for(UNDRAWN)("a piece that %s gives no port", async ([, [holds, lines]]) => {
  serve(reading({ ...CARD, ...holds }, lines));

  await expect(pieceOf(CREDENTIALS, AT, sender(), lacking())).resolves.toEqual({ kind: "undrawn" });
});
