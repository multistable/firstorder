// SPDX-License-Identifier: Apache-2.0
// What a yes on Overview is to: what stood there when the reader was asked, however often the page was read again
// by itself since.
import type { Waiting } from "firstorder/contracts/asks-page";
import { afterEach, expect, test, vi } from "vitest";

import type { Facts } from "../../src/pages/overview/adapter/adapter.ts";
import type { Answers, Asked } from "../helpers/card.ts";
import { answerOf } from "../helpers/envelope.ts";
import { opensOverview } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { askedCard, waiting, type Work, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The day was not read, where the test asks for its facts. */
class NotRead extends Error {}

/** A page of one reader, and its server, which holds what the test last said. */
interface Page {
  /** Reads the page again by itself, of a server that holds this by now, and returns its facts. */
  readonly ticks: (work: Work) => Promise<Facts>;
  /** Has the reader ask to read an ask of it again. */
  readonly looksAgain: (at: string) => void;
  /** Returns what was sent since this was last read. */
  readonly sent: () => readonly [to: string, body: unknown][];
  readonly server: { work: Work; instead: (asked: Asked) => ReturnType<Answers> | undefined };
}

/** Opens a page of one reader, which nothing was read of yet. */
async function opened(): Promise<Page> {
  const server: Page["server"] = { work: {}, instead: vi.fn<() => undefined>() };
  const asked = serve((one) => server.instead(one) ?? working(server.work)(one));
  const { calls } = opensOverview();
  await calls.who();
  return {
    server,
    looksAgain: calls.looksAgain,
    ticks: async (work) => {
      server.work = work;
      const reading = await calls.whole();
      if (reading.kind !== "read") {
        throw new NotRead(reading.kind);
      }
      return reading.facts;
    },
    sent: () =>
      asked
        .splice(0)
        .filter(({ to }) => to.startsWith("POST"))
        .map(({ to, body }) => [to, body]),
  };
}

/** Returns the sign-off that waits on the card of this number, which stands at a revision by now. */
function signOff(number: number, revision: number): Waiting {
  return waiting(number, "signoff", { card: { ...askedCard(number), revision } });
}

/** Returns a day on which the sign-off of one card waits, which stands at a revision by now. */
function at(revision: number): Work {
  return { asks: [signOff(9, revision)] };
}

/** Where a sign-off of that card is sent that expects it at a revision. */
function expecting(revision: number): string {
  return `POST /v1/orgs/quillmoor/cards/c-9/check?expect=${String(revision)}`;
}

/** What the server says to a sign-off that expects another revision than the card's. */
const STALE = { code: "stale", class: "conflict" };

/**
 * A sign-off is of the piece as it stood when the reader was asked, and is refused once a patch came in since.
 *
 * Scenario: a sign-off waits while its card is at revision 49. A patch comes in, so that it is at 50, and the page
 * is read again by itself, and once more. The reader signs off. Then they read it again, as the refusal has them
 * do, and sign off.
 *
 * Expected behavior:
 * - the first names the revision 49, and is refused in the server's words;
 * - the second names 50, which they looked at, and is done.
 */
test("a sign-off names the revision at which its row first came", async () => {
  const { ticks, looksAgain, sent } = await opened();
  await ticks(at(49));
  await ticks(at(50));
  const { acts } = await ticks(at(50));
  const refused = await acts.signOff("9");
  looksAgain("9");
  const again = await ticks(at(50));
  const done = await again.acts.signOff("9");

  expect(refused).toMatchObject(STALE);
  expect(done).toBe("done");
  expect(sent().map(([to]) => to)).toEqual([expecting(49), expecting(50)]);
});

/**
 * A row that went from the page begins anew as it comes back.
 *
 * Scenario: a sign-off waits while its card is at revision 49. Somebody else gives it, and the page is read again by
 * itself with nothing that waits. A patch comes in, so that a sign-off waits once more, at 51, and the reader signs off.
 *
 * Expected behavior:
 * - the sign-off names 51, at which the row came the second time, and is done.
 */
test("a sign-off that went from the page is of what stood there as it came back", async () => {
  const { ticks, sent } = await opened();
  await ticks(at(49));
  await ticks({ asks: [] });
  const { acts } = await ticks(at(51));
  const done = await acts.signOff("9");

  expect(done).toBe("done");
  expect(sent().map(([to]) => to)).toEqual([expecting(51)]);
});

/**
 * An acceptance is of the brief that stood there when the reader was asked, and not of one that was written since.
 *
 * Scenario: an acceptance waits while the brief is at revision 3. It is written anew, which ends no ask, and the page
 * is read again by itself. The reader accepts. Then they read it again and accept.
 *
 * Expected behavior:
 * - the first names the revision 3, which the server judges, and the second names 4.
 */
test("an acceptance names the brief that stood there as its row first came", async () => {
  const { ticks, looksAgain, sent } = await opened();
  const asks = [waiting(2, "acceptance")];
  await ticks({ asks, brief: 3 });
  const { acts } = await ticks({ asks, brief: 4 });
  await acts.accept("2");
  looksAgain("2");
  const again = await ticks({ asks, brief: 4 });
  await again.acts.accept("2");

  const to = "POST /v1/orgs/quillmoor/cards/c-2/accept";
  expect(sent()).toEqual([
    [to, { brief_revision: 3 }],
    [to, { brief_revision: 4 }],
  ]);
});

/** A question on the card of that sign-off. */
const QUESTION = waiting(5, "question", {
  card: askedCard(9),
  options: [{ key: "night", text: "At night" }],
});

/** Returns what answers the answer of that question, which two lines wrote, as it leaves the card at a revision; and nothing else. */
function leavesAt(revision: number): Page["server"]["instead"] {
  return ({ to }) =>
    to.endsWith("/answer") ? answerOf({ card: "c-9", revision, seqs: [60, 61] }) : undefined;
}

/**
 * An act of the reader's own moves what their other yes on that card is to, as far as that act and no further.
 *
 * Scenario: a question and a sign-off wait on one card, which is at revision 49, and a sign-off on another, at 43.
 * The reader answers the question, which leaves the card at 51. The page is read again: once as the card stands
 * there, and once after somebody wrote about it meanwhile, so that it is at 52. The other card moved on to 44. They
 * sign off both.
 *
 * Expected behavior:
 * - each time the sign-off of the one card names 51: it is done where that is where the card stands, and refused
 *   where somebody wrote since;
 * - that of the other card names 43 still, and is refused.
 */
test.for([
  [51, "done"],
  [52, expect.objectContaining(STALE) as unknown],
] as const)("an own act moves a yes to what it wrote, on a card at %i", async ([by, ended]) => {
  const { ticks, server, sent } = await opened();
  const before = await ticks({ asks: [signOff(3, 43), QUESTION, signOff(9, 49)] });
  server.instead = leavesAt(51);
  await before.acts.answer("5", "night");
  const { acts } = await ticks({ asks: [signOff(3, 44), signOff(9, by)] });
  sent();
  const signed = [await acts.signOff("9"), await acts.signOff("3")];

  expect(signed).toEqual([ended, expect.objectContaining(STALE)]);
  expect(sent().map(([to]) => to)).toEqual([
    expecting(51),
    "POST /v1/orgs/quillmoor/cards/c-3/check?expect=43",
  ]);
});

/**
 * An act of the reader's own moves no other yes of theirs over a line that somebody else wrote before it.
 *
 * Scenario: a question and a sign-off wait on one card, which is at revision 49. Somebody writes about it, so that it
 * is at 50, and the page was not read since. The reader answers the question, in two lines, which leaves the card at
 * 52. The page is read again, and they sign off. Then they read it again, and sign off.
 *
 * Expected behavior:
 * - the first sign-off names 49 still, and is refused in the server's words;
 * - the second names 52, which they looked at, and is done.
 */
test("an own act moves no yes over what somebody else wrote before it", async () => {
  const { ticks, looksAgain, server, sent } = await opened();
  const before = await ticks({ asks: [QUESTION, signOff(9, 49)] });
  server.instead = leavesAt(52);
  await before.acts.answer("5", "night");
  const { acts } = await ticks(at(52));
  sent();
  const refused = await acts.signOff("9");
  looksAgain("9");
  const again = await ticks(at(52));
  const done = await again.acts.signOff("9");

  expect(refused).toMatchObject(STALE);
  expect(done).toBe("done");
  expect(sent().map(([to]) => to)).toEqual([expecting(49), expecting(52)]);
});

/**
 * "Read it again" is answered by a reading that began after it, and is not lost where that one fails.
 *
 * Scenario: a sign-off waits at revision 49, and the card moves on to 50. The reader asks to read it again while a
 * reading is under way; then a reading fails; and then one is answered. They sign off after the first and the last.
 *
 * Expected behavior:
 * - after the first, which may have been read before they asked, the sign-off names 49 still;
 * - after the last it names 50.
 */
test("what is read again is what was read after the reader asked", async () => {
  const { ticks, looksAgain, server, sent } = await opened();
  await ticks(at(49));
  const under = ticks(at(50));
  looksAgain("9");
  const first = await under;
  await first.acts.signOff("9");
  server.instead = () => "nothing";
  await expect(ticks(at(50))).rejects.toThrow(NotRead);
  server.instead = vi.fn<() => undefined>();
  const last = await ticks(at(50));
  await last.acts.signOff("9");

  expect(sent().map(([to]) => to)).toEqual([expecting(49), expecting(50)]);
});
